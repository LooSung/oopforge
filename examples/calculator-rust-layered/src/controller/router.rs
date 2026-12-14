use std::any::Any;
use std::sync::Arc;

use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use tower_http::catch_panic::CatchPanicLayer;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::api_error::ApiError;
use super::calculator_controller;
use crate::service::CalculatorService;

#[derive(OpenApi)]
#[openapi(tags((name = "Calculator", description = "Arithmetic calculation (layered 3-tier)")))]
struct ApiDoc;

pub fn router(service: Arc<CalculatorService>) -> Router {
    let (routes, api) = OpenApiRouter::<Arc<CalculatorService>>::with_openapi(ApiDoc::openapi())
        .routes(routes!(calculator_controller::calculate))
        .split_for_parts();
    routes
        .with_state(service)
        .route("/v3/api-docs", get(move || async move { Json(api) }))
        .layer(CatchPanicLayer::custom(internal_error))
}

fn internal_error(_panic: Box<dyn Any + Send + 'static>) -> Response {
    ApiError::Internal.into_response()
}
