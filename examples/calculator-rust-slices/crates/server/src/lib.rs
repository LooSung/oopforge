//! The composition crate: the only crate that lists the features. `connect` opens the
//! database and lets each feature create its tables; `compose` only wires; `openapi` needs
//! no database. A library, so tests build the same wiring that `main` serves.

mod results;

use std::error::Error;
use std::sync::Arc;

use axum::extract::FromRef;
use axum::routing::get;
use axum::{Json, Router};
use calculation::CalculationService;
use memory::MemoryService;
use store::Db;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::results::Results;

pub type StartError = Box<dyn Error + Send + Sync>;

pub async fn connect(url: &str) -> Result<Db, StartError> {
    let db = Db::connect(url).await?;
    calculation::prepare(&db).await?;
    memory::prepare(&db).await?;
    Ok(db)
}

pub fn compose(db: Db) -> Router {
    serve(Features::new(db))
}

/// The router and `/v3/api-docs` come from the one route table.
fn serve(features: Features) -> Router {
    let (routes, document) = route_table().split_for_parts();
    let routes = routes
        .route("/v3/api-docs", get(move || async move { Json(document) }))
        .with_state(features);
    web::catch_panics(routes)
}

pub fn openapi() -> utoipa::openapi::OpenApi {
    route_table().into_openapi()
}

#[derive(OpenApi)]
#[openapi(info(
    title = "calculator",
    description = "Calculator with memory (feature slices)"
))]
struct ApiDoc;

/// Every feature's routes, merged once. An access gate, when the product has one, is
/// applied in this function so that no route is served without it.
fn route_table() -> OpenApiRouter<Features> {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(calculation::http::routes())
        .merge(memory::http::routes())
}

#[derive(Clone, FromRef)]
struct Features {
    calculation: Arc<CalculationService>,
    memory: Arc<MemoryService>,
}

impl Features {
    fn new(db: Db) -> Self {
        let calculation = Arc::new(CalculationService::new(db.clone()));
        let results = Arc::new(Results::new(Arc::clone(&calculation)));
        Self {
            memory: Arc::new(MemoryService::new(db, results)),
            calculation,
        }
    }
}

/// `compose` wires the real lookup, so a panic needs a stand-in behind the same `serve`.
#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use domain::CalculationId;
    use memory::{CalculationResults, LookupFailed};
    use tower::ServiceExt;

    use super::*;

    struct Panicking;

    #[async_trait]
    impl CalculationResults for Panicking {
        async fn result_of(&self, _: &CalculationId) -> Result<Option<f64>, LookupFailed> {
            panic!("forced internal detail")
        }
    }

    #[tokio::test]
    async fn a_panic_answers_500_without_its_message() {
        let db = connect("sqlite::memory:").await.unwrap();
        let memory = Arc::new(MemoryService::new(db.clone(), Arc::new(Panicking)));
        let calculation = Arc::new(CalculationService::new(db));
        let body = r#"{"calculationId":"00000000-0000-0000-0000-000000000001"}"#;
        let request = Request::post("/api/v1/memory/additions")
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();

        let response = serve(Features {
            calculation,
            memory,
        })
        .oneshot(request)
        .await
        .unwrap();

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let expected =
            r#"{"code":"internal_error","message":"The request could not be completed."}"#;
        assert_eq!(bytes, expected.as_bytes());
    }
}
