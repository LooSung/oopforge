use axum::extract::OptionalFromRequestParts;
use axum::http::HeaderValue;
use axum::http::request::Parts;

use super::api_error::ApiError;

const MAX_LENGTH: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct IdempotencyKey(String);

impl IdempotencyKey {
    fn parse(value: &HeaderValue) -> Result<Self, ApiError> {
        let key = value.to_str().map_err(|_| ApiError::InvalidRequest)?;
        if key.trim().is_empty() || key.len() > MAX_LENGTH {
            return Err(ApiError::InvalidRequest);
        }
        Ok(Self(key.to_owned()))
    }
}

impl<S: Send + Sync> OptionalFromRequestParts<S> for IdempotencyKey {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Option<Self>, ApiError> {
        let header = parts.headers.get("idempotency-key");
        header.map(Self::parse).transpose()
    }
}
