//! Every statement of the memory feature, run on the real engine by this crate's tests.
//! Private to `app`: `http` cannot name it (E0603).

use domain::{DomainError, Register};
use sqlx::Row;
use store::Db;

use super::MemoryError;

const CREATE_TABLE: &str = "CREATE TABLE IF NOT EXISTS memory (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    value REAL,
    version INTEGER NOT NULL
)";
const INSERT_EMPTY: &str = "INSERT OR IGNORE INTO memory (id, value, version) VALUES (1, NULL, 0)";
const SELECT: &str = "SELECT value, version FROM memory WHERE id = 1";
const UPDATE_IF_UNCHANGED: &str =
    "UPDATE memory SET value = ?, version = version + 1 WHERE id = 1 AND version = ?";

pub(super) struct Stored {
    pub(super) register: Register,
    pub(super) version: i64,
}

/// The last place the cause exists: it is logged here and the feature error carries none.
impl From<sqlx::Error> for MemoryError {
    fn from(cause: sqlx::Error) -> Self {
        tracing::error!(%cause, "A memory statement failed");
        Self::Failed
    }
}

pub(super) async fn create_table(db: &Db) -> Result<(), MemoryError> {
    sqlx::query(CREATE_TABLE).execute(db.pool()).await?;
    sqlx::query(INSERT_EMPTY).execute(db.pool()).await?;
    Ok(())
}

pub(super) async fn read(db: &Db) -> Result<Stored, MemoryError> {
    let row = sqlx::query(SELECT).fetch_one(db.pool()).await?;
    let value: Option<f64> = row.try_get("value")?;
    Ok(Stored {
        register: Register::restore(value).map_err(corrupt)?,
        version: row.try_get("version")?,
    })
}

fn corrupt(rule: DomainError) -> MemoryError {
    tracing::error!(%rule, "The stored memory breaks a domain rule");
    MemoryError::Failed
}

/// Zero rows written means another request wrote first.
pub(super) async fn write(db: &Db, register: Register, read: i64) -> Result<(), MemoryError> {
    let written = sqlx::query(UPDATE_IF_UNCHANGED)
        .bind(register.value())
        .bind(read)
        .execute(db.pool())
        .await?;
    if written.rows_affected() == 0 {
        return Err(MemoryError::Changed);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use async_trait::async_trait;
    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use domain::CalculationId;
    use tower::ServiceExt;

    use super::*;
    use crate::{CalculationResults, LookupFailed, MemoryService};

    /// A `REAL` column stores the infinity that `9e999` overflows to.
    const PLANT_INFINITY: &str = "UPDATE memory SET value = 9e999 WHERE id = 1";
    const INTERNAL_ERROR: &str =
        r#"{"code":"internal_error","message":"The request could not be completed."}"#;

    struct One;

    #[async_trait]
    impl CalculationResults for One {
        async fn result_of(&self, _: &CalculationId) -> Result<Option<f64>, LookupFailed> {
            Ok(Some(1.0))
        }
    }

    async fn planted() -> Db {
        let db = Db::connect("sqlite::memory:").await.unwrap();
        create_table(&db).await.unwrap();
        sqlx::query(PLANT_INFINITY)
            .execute(db.pool())
            .await
            .unwrap();
        db
    }

    async fn answer(routes: &Router, request: Request<Body>) -> (StatusCode, String) {
        let response = routes.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn a_stored_infinity_is_a_failure_and_never_an_empty_register() {
        let refused = read(&planted().await).await;

        assert_eq!(refused.err(), Some(MemoryError::Failed));
    }

    #[tokio::test]
    async fn a_stored_infinity_answers_500_for_mr_and_for_m_plus() {
        let service = Arc::new(MemoryService::new(planted().await, Arc::new(One)));
        let (routes, _document) = crate::http::routes()
            .with_state::<()>(service)
            .split_for_parts();
        let recall = Request::get("/api/v1/memory").body(Body::empty()).unwrap();
        let add = Request::post("/api/v1/memory/additions")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"calculationId":"00000000-0000-0000-0000-000000000001"}"#,
            ))
            .unwrap();

        for request in [recall, add] {
            let expected = (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL_ERROR.to_owned());
            assert_eq!(answer(&routes, request).await, expected);
        }
    }

    #[tokio::test]
    async fn a_write_from_a_stale_read_is_refused_and_changes_nothing() {
        let db = Db::connect("sqlite::memory:").await.unwrap();
        create_table(&db).await.unwrap();
        let stale = read(&db).await.unwrap();
        write(&db, Register::Holding(1.0), stale.version)
            .await
            .unwrap();

        let refused = write(&db, Register::Holding(2.0), stale.version).await;

        assert_eq!(refused, Err(MemoryError::Changed));
        let now = read(&db).await.unwrap();
        assert_eq!(now.register, Register::Holding(1.0));
        assert_eq!(now.version, stale.version + 1);
    }
}
