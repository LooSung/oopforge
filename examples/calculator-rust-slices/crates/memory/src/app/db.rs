//! Every statement of the memory feature, run on the real engine by this crate's tests.
//! Private to `app`: `http` cannot name it (E0603).

use domain::Register;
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
        register: value.map_or(Register::Empty, Register::Holding),
        version: row.try_get("version")?,
    })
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
    use super::*;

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
