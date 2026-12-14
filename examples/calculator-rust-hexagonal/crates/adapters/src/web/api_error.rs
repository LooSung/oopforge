use application::provided::CalculateError;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ApiError {
    InvalidRequest,
    IdempotencyConflict,
    CalculationRejected,
    Internal,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct ApiErrorBody {
    code: &'static str,
    message: &'static str,
}

impl ApiError {
    fn status(self) -> StatusCode {
        match self {
            Self::InvalidRequest => StatusCode::BAD_REQUEST,
            Self::IdempotencyConflict => StatusCode::CONFLICT,
            Self::CalculationRejected => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn body(self) -> ApiErrorBody {
        let (code, message) = match self {
            Self::InvalidRequest => ("invalid_request", "The request is invalid."),
            Self::IdempotencyConflict => (
                "idempotency_conflict",
                "The idempotency key was already used for a different request.",
            ),
            Self::CalculationRejected => (
                "calculation_rejected",
                "The calculation could not be performed.",
            ),
            Self::Internal => ("internal_error", "The request could not be completed."),
        };
        ApiErrorBody { code, message }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status(), Json(self.body())).into_response()
    }
}

/// Every rejection, including a missing `Content-Type` (axum 415) and an oversized body
/// (axum 413), answers 400 without serde's detail.
impl From<JsonRejection> for ApiError {
    fn from(_: JsonRejection) -> Self {
        Self::InvalidRequest
    }
}

/// The port's cause is logged here, the last place it exists; the body never carries it.
impl From<CalculateError> for ApiError {
    fn from(error: CalculateError) -> Self {
        match error {
            CalculateError::Rejected(_) => Self::CalculationRejected,
            CalculateError::Failed(cause) => {
                tracing::error!(%cause, "Unexpected calculation request failure");
                Self::Internal
            }
        }
    }
}
