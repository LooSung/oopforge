use axum::extract::{FromRequestParts, Path};
use axum::http::request::Parts;
use domain::CalculationId;

use super::api_error::ApiError;

/// The `{calculationId}` segment; anything that is not a UUID answers 400.
pub(crate) struct CalculationIdPath(pub(crate) CalculationId);

impl<S: Send + Sync> FromRequestParts<S> for CalculationIdPath {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let Path(raw) = Path::<String>::from_request_parts(parts, state)
            .await
            .map_err(|_| ApiError::InvalidRequest)?;
        raw.parse().map(Self).map_err(|_| ApiError::InvalidRequest)
    }
}
