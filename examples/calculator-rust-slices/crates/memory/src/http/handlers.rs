use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use domain::CalculationId;
use web::{ApiError, ApiErrorBody, JsonObject};

use super::wire::{AdditionRequest, MemoryResponse};
use crate::MemoryService;

/// M+: add a kept calculation's result to the memory
#[utoipa::path(
    post,
    path = "/api/v1/memory/additions",
    tag = "Memory",
    request_body = AdditionRequest,
    responses(
        (status = 200, body = MemoryResponse),
        (status = 400, body = ApiErrorBody),
        (status = 404, body = ApiErrorBody),
        (status = 409, body = ApiErrorBody),
        (status = 422, body = ApiErrorBody),
        (status = 500, body = ApiErrorBody),
    ),
)]
pub(super) async fn add(
    State(service): State<Arc<MemoryService>>,
    body: JsonObject,
) -> Result<Json<MemoryResponse>, ApiError> {
    let request: AdditionRequest = body.decode()?;
    let id: CalculationId = request
        .calculation_id
        .parse()
        .map_err(|_| ApiError::INVALID_REQUEST)?;
    let register = service.add(&id).await?;
    Ok(Json(register.into()))
}

/// MR: read the memory
#[utoipa::path(
    get,
    path = "/api/v1/memory",
    tag = "Memory",
    responses(
        (status = 200, body = MemoryResponse),
        (status = 500, body = ApiErrorBody),
    ),
)]
pub(super) async fn recall(
    State(service): State<Arc<MemoryService>>,
) -> Result<Json<MemoryResponse>, ApiError> {
    let register = service.recall().await?;
    Ok(Json(register.into()))
}
