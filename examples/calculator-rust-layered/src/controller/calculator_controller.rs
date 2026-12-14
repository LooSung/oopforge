use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use super::api_error::{ApiError, ApiErrorBody};
use super::calculate_request::CalculateRequest;
use super::calculation_response::CalculationResponse;
use super::json_object::JsonObject;
use crate::service::CalculatorService;

/// Perform a calculation
#[utoipa::path(
    post,
    path = "/api/v1/calculations",
    tag = "Calculator",
    request_body = CalculateRequest,
    responses(
        (status = 201, body = CalculationResponse),
        (status = 400, body = ApiErrorBody),
        (status = 422, body = ApiErrorBody),
        (status = 500, body = ApiErrorBody),
    ),
)]
pub(crate) async fn calculate(
    State(service): State<Arc<CalculatorService>>,
    body: JsonObject,
) -> Result<(StatusCode, Json<CalculationResponse>), ApiError> {
    let request: CalculateRequest = body.decode()?;
    let result = service.calculate(request.into())?;
    Ok((StatusCode::CREATED, Json(result.into())))
}
