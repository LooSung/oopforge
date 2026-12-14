use std::num::NonZeroUsize;

use axum::extract::{FromRequestParts, Query};
use serde::Deserialize;

use super::api_error::ApiError;

const DEFAULT_LIMIT: NonZeroUsize = match NonZeroUsize::new(20) {
    Some(limit) => limit,
    None => NonZeroUsize::MIN,
};

/// Zero, a negative number, and text fail to parse, so no use case has to check the limit.
#[derive(Deserialize, FromRequestParts)]
#[from_request(via(Query), rejection(ApiError))]
pub(crate) struct HistoryParams {
    limit: Option<NonZeroUsize>,
}

impl HistoryParams {
    pub(crate) fn limit(&self) -> NonZeroUsize {
        self.limit.unwrap_or(DEFAULT_LIMIT)
    }
}
