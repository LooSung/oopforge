use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use domain::CalculationId;
use web::{ApiError, ApiErrorBody, JsonObject, ParsedPath};

use super::calculate_request::CalculateRequest;
use super::calculation_response::CalculationResponse;
use crate::CalculationService;

/// Perform a calculation and keep it
#[utoipa::path(
    post,
    path = "/api/v1/calculations",
    tag = "Calculation",
    request_body = CalculateRequest,
    responses(
        (status = 201, body = CalculationResponse),
        (status = 400, body = ApiErrorBody),
        (status = 422, body = ApiErrorBody),
        (status = 500, body = ApiErrorBody),
    ),
)]
pub(super) async fn calculate(
    State(service): State<Arc<CalculationService>>,
    body: JsonObject,
) -> Result<(StatusCode, Json<CalculationResponse>), ApiError> {
    let (operand_a, operator, operand_b) = body.decode::<CalculateRequest>()?.operands();
    let calculation = service.calculate(operand_a, operator, operand_b).await?;
    Ok((StatusCode::CREATED, Json(calculation.into())))
}

/// Read a kept calculation
#[utoipa::path(
    get,
    path = "/api/v1/calculations/{calculationId}",
    tag = "Calculation",
    params(("calculationId" = String, Path, description = "The id the POST answered")),
    responses(
        (status = 200, body = CalculationResponse),
        (status = 400, body = ApiErrorBody),
        (status = 404, body = ApiErrorBody),
        (status = 500, body = ApiErrorBody),
    ),
)]
pub(super) async fn find(
    State(service): State<Arc<CalculationService>>,
    ParsedPath(id): ParsedPath<CalculationId>,
) -> Result<Json<CalculationResponse>, ApiError> {
    let found = service.find(&id).await?;
    let calculation = found.ok_or(ApiError::CALCULATION_NOT_FOUND)?;
    Ok(Json(calculation.into()))
}
