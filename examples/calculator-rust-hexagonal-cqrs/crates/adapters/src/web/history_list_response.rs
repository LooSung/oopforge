use application::query::HistorySummary;
use serde::Serialize;
use utoipa::ToSchema;

use super::api_error::ApiError;
use super::history_entry_response::HistoryEntryResponse;

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct HistoryListResponse {
    items: Vec<HistoryEntryResponse>,
}

impl TryFrom<Vec<HistorySummary>> for HistoryListResponse {
    type Error = ApiError;

    fn try_from(summaries: Vec<HistorySummary>) -> Result<Self, ApiError> {
        let entries = summaries.into_iter().map(HistoryEntryResponse::try_from);
        Ok(Self {
            items: entries.collect::<Result<_, _>>()?,
        })
    }
}
