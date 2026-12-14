use std::sync::Arc;

use application::command::Calculate;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use super::api_error::{ApiError, ApiErrorBody};
use super::calculate_request::CalculateRequest;
use super::calculation_created_response::CalculationCreatedResponse;
use super::json_object::JsonObject;

#[utoipa::path(
    post,
    path = "/api/v1/calculations",
    request_body = CalculateRequest,
    responses(
        (status = 201, body = CalculationCreatedResponse),
        (status = 400, body = ApiErrorBody),
        (status = 422, body = ApiErrorBody),
        (status = 500, body = ApiErrorBody),
    ),
)]
pub(crate) async fn calculate(
    State(calculate): State<Arc<dyn Calculate>>,
    body: JsonObject,
) -> Result<(StatusCode, Json<CalculationCreatedResponse>), ApiError> {
    let request: CalculateRequest = body.decode()?;
    let id = calculate.handle(request.into())?;
    Ok((StatusCode::CREATED, Json(id.into())))
}
