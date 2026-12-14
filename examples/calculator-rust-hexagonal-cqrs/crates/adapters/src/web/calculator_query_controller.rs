use std::sync::Arc;

use application::query::CalculationHistory;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use super::api_error::{ApiError, ApiErrorBody};
use super::calculation_id_path::CalculationIdPath;
use super::history_entry_response::HistoryEntryResponse;
use super::history_list_response::HistoryListResponse;
use super::history_params::HistoryParams;

#[utoipa::path(
    get,
    path = "/api/v1/calculations/history",
    params(
        ("limit" = Option<u32>, Query, minimum = 1, description = "Most recent first; 20 by default"),
    ),
    responses(
        (status = 200, body = HistoryListResponse),
        (status = 400, body = ApiErrorBody),
        (status = 500, body = ApiErrorBody),
    ),
)]
pub(crate) async fn list_history(
    State(history): State<Arc<dyn CalculationHistory>>,
    params: HistoryParams,
) -> Result<Json<HistoryListResponse>, ApiError> {
    let summaries = history.list_recent(params.limit())?;
    Ok(Json(summaries.try_into()?))
}

#[utoipa::path(
    get,
    path = "/api/v1/calculations/{calculationId}",
    params(("calculationId" = String, Path, description = "The id the command answered")),
    responses(
        (status = 200, body = HistoryEntryResponse),
        (status = 400, body = ApiErrorBody),
        (status = 404, description = "No calculation has this id"),
        (status = 500, body = ApiErrorBody),
    ),
)]
pub(crate) async fn get_calculation(
    State(history): State<Arc<dyn CalculationHistory>>,
    CalculationIdPath(id): CalculationIdPath,
) -> Result<Response, ApiError> {
    let Some(summary) = history.find_by_id(id)? else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    Ok(Json(HistoryEntryResponse::try_from(summary)?).into_response())
}
