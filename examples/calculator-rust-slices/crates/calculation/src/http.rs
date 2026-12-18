//! Routes, wire records, and the HTTP answer for each `CalculationError`. Calls `app` only.

mod calculate_request;
mod calculation_response;
mod handlers;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use web::ApiError;

use crate::{CalculationError, CalculationService};

/// Without state: the composition crate merges it and supplies the service once, so the
/// OpenAPI document builds without a database.
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<CalculationService>: FromRef<S>,
{
    OpenApiRouter::default()
        .routes(routes!(handlers::calculate))
        .routes(routes!(handlers::find))
}

impl From<CalculationError> for ApiError {
    fn from(error: CalculationError) -> Self {
        match error {
            CalculationError::Rejected(rule) => rule.into(),
            CalculationError::Failed => Self::INTERNAL,
        }
    }
}
