use std::any::Any;

use axum::Router;
use axum::response::{IntoResponse, Response};
use tower_http::catch_panic::CatchPanicLayer;

use crate::ApiError;

/// A panic answers 500 `internal_error`; the panic message stays out of the body.
pub fn catch_panics(router: Router) -> Router {
    router.layer(CatchPanicLayer::custom(internal_error))
}

fn internal_error(_panic: Box<dyn Any + Send + 'static>) -> Response {
    tracing::error!("Unexpected request failure");
    ApiError::INTERNAL.into_response()
}
