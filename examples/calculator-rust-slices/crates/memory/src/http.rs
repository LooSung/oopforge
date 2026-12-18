//! Routes, wire records, and the HTTP answer for each `MemoryError`. Calls `app` only.

mod handlers;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use axum::http::StatusCode;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use web::ApiError;

use crate::{MemoryError, MemoryService};

const MEMORY_CHANGED: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "memory_changed",
    "The memory changed while the request ran; send it again.",
);

/// Without state: the composition crate merges it and supplies the service once, so the
/// OpenAPI document builds without a database.
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<MemoryService>: FromRef<S>,
{
    OpenApiRouter::default()
        .routes(routes!(handlers::add))
        .routes(routes!(handlers::recall))
}

impl From<MemoryError> for ApiError {
    fn from(error: MemoryError) -> Self {
        match error {
            MemoryError::CalculationNotFound => Self::CALCULATION_NOT_FOUND,
            MemoryError::Changed => MEMORY_CHANGED,
            MemoryError::Rejected(rule) => rule.into(),
            MemoryError::Lookup(cause) => {
                tracing::error!(%cause, "The calculation lookup failed");
                Self::INTERNAL
            }
            MemoryError::Failed => Self::INTERNAL,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_memory_answers_409_memory_changed() {
        let answer = ApiError::from(MemoryError::Changed);

        assert_eq!(answer.status(), StatusCode::CONFLICT);
        assert_eq!(answer.code(), "memory_changed");
    }
}
