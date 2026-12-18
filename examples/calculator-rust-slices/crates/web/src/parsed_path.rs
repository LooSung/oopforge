use std::str::FromStr;

use axum::extract::{FromRequestParts, Path};
use axum::http::request::Parts;

use crate::ApiError;

/// One path segment parsed with `FromStr`, so a domain type needs no serde. A rejected or
/// unparsable segment answers 400 `invalid_request`.
pub struct ParsedPath<T>(pub T);

impl<T: FromStr, S: Send + Sync> FromRequestParts<S> for ParsedPath<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let Path(raw) = Path::<String>::from_request_parts(parts, state).await?;
        raw.parse().map(Self).map_err(|_| ApiError::INVALID_REQUEST)
    }
}
