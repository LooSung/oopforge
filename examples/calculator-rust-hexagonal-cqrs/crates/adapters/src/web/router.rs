use std::any::Any;
use std::sync::Arc;

use application::command::Calculate;
use application::query::CalculationHistory;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use tower_http::catch_panic::CatchPanicLayer;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::api_error::ApiError;
use super::{calculator_command_controller, calculator_query_controller};

#[derive(OpenApi)]
struct ApiDoc;

pub fn router(calculate: Arc<dyn Calculate>, history: Arc<dyn CalculationHistory>) -> Router {
    let (routes, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(command_routes(calculate))
        .merge(query_routes(history))
        .split_for_parts();
    routes
        .route("/v3/api-docs", get(move || async move { Json(api) }))
        .layer(CatchPanicLayer::custom(internal_error))
}

fn command_routes(calculate: Arc<dyn Calculate>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(calculator_command_controller::calculate))
        .with_state(calculate)
}

fn query_routes(history: Arc<dyn CalculationHistory>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(calculator_query_controller::list_history))
        .routes(routes!(calculator_query_controller::get_calculation))
        .with_state(history)
}

fn internal_error(_panic: Box<dyn Any + Send + 'static>) -> Response {
    tracing::error!("Unexpected calculation request failure");
    ApiError::Internal.into_response()
}
