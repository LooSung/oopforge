use std::any::Any;
use std::sync::Arc;

use application::service::CalculateService;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use tower_http::catch_panic::CatchPanicLayer;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::api_error::ApiError;
use super::calculator_controller;
use super::correlation_audit::correlation_audit;
use super::idempotent_calculation_handler::IdempotentCalculationHandler;
use crate::audit::InMemoryAuditAdapter;

#[derive(OpenApi)]
struct ApiDoc;

/// The last `layer` is the outermost: the correlation and audit middleware must see the 500
/// that the panic layer makes.
pub fn router(calculate: Arc<CalculateService>, audit: Arc<InMemoryAuditAdapter>) -> Router {
    let handler = Arc::new(IdempotentCalculationHandler::new(calculate));
    let (routes, api) =
        OpenApiRouter::<Arc<IdempotentCalculationHandler>>::with_openapi(ApiDoc::openapi())
            .routes(routes!(calculator_controller::calculate))
            .split_for_parts();
    routes
        .with_state(handler)
        .route("/v3/api-docs", get(move || async move { Json(api) }))
        .layer(CatchPanicLayer::custom(internal_error))
        .layer(axum::middleware::from_fn_with_state(
            audit,
            correlation_audit,
        ))
}

fn internal_error(_panic: Box<dyn Any + Send + 'static>) -> Response {
    tracing::error!("Unexpected calculation request failure");
    ApiError::Internal.into_response()
}
