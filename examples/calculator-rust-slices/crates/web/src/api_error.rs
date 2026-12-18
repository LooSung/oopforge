use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use domain::DomainError;
use serde::Serialize;
use utoipa::ToSchema;

/// A status and a stable `code`; the body never carries a cause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: &'static str,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ApiErrorBody {
    code: &'static str,
    message: &'static str,
}

impl ApiError {
    pub const INVALID_REQUEST: Self = Self::new(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        "The request is invalid.",
    );
    pub const CALCULATION_REJECTED: Self = Self::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "calculation_rejected",
        "The calculation could not be performed.",
    );
    /// Shared: both features answer it, for a GET and for an M+.
    pub const CALCULATION_NOT_FOUND: Self = Self::new(
        StatusCode::NOT_FOUND,
        "calculation_not_found",
        "No calculation has this ID.",
    );
    pub const INTERNAL: Self = Self::new(
        StatusCode::INTERNAL_SERVER_ERROR,
        "internal_error",
        "The request could not be completed.",
    );

    /// For a feature's own codes, such as `404 calculation_not_found`.
    pub const fn new(status: StatusCode, code: &'static str, message: &'static str) -> Self {
        Self {
            status,
            code,
            message,
        }
    }

    pub fn status(self) -> StatusCode {
        self.status
    }

    pub fn code(self) -> &'static str {
        self.code
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ApiErrorBody {
            code: self.code,
            message: self.message,
        };
        (self.status, Json(body)).into_response()
    }
}

/// Every rejection, including a missing `Content-Type` (axum 415) and an oversized body
/// (axum 413), answers 400 without serde's detail.
impl From<JsonRejection> for ApiError {
    fn from(_: JsonRejection) -> Self {
        Self::INVALID_REQUEST
    }
}

/// Includes a segment that is not UTF-8 once percent-decoded, such as `%FF`.
impl From<PathRejection> for ApiError {
    fn from(_: PathRejection) -> Self {
        Self::INVALID_REQUEST
    }
}

impl From<DomainError> for ApiError {
    fn from(_: DomainError) -> Self {
        Self::CALCULATION_REJECTED
    }
}
