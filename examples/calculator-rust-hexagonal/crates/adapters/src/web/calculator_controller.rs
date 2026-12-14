use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use super::api_error::{ApiError, ApiErrorBody};
use super::calculate_request::CalculateRequest;
use super::calculation_response::CalculationResponse;
use super::idempotency_key::IdempotencyKey;
use super::idempotent_calculation_handler::IdempotentCalculationHandler;
use super::json_object::JsonObject;

#[utoipa::path(
    post,
    path = "/calculations",
    request_body = CalculateRequest,
    params(
        ("Idempotency-Key" = Option<String>, Header, description = "Replays the first result of the same request"),
        ("X-Correlation-Id" = Option<String>, Header, description = "Echoed when it matches [A-Za-z0-9._:-]{1,128}"),
    ),
    responses(
        (status = 201, body = CalculationResponse),
        (status = 400, body = ApiErrorBody),
        (status = 409, body = ApiErrorBody),
        (status = 422, body = ApiErrorBody),
        (status = 500, body = ApiErrorBody),
    ),
)]
pub(crate) async fn calculate(
    State(handler): State<Arc<IdempotentCalculationHandler>>,
    idempotency_key: Option<IdempotencyKey>,
    body: JsonObject,
) -> Result<(StatusCode, Json<CalculationResponse>), ApiError> {
    let request: CalculateRequest = body.decode()?;
    let response = handler.handle(request, idempotency_key)?;
    Ok((StatusCode::CREATED, Json(response)))
}
