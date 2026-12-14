use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use tracing::Instrument;
use uuid::Uuid;

use crate::audit::InMemoryAuditAdapter;

static CORRELATION_ID: HeaderName = HeaderName::from_static("x-correlation-id");

/// The outermost layer, so rejections and caught panics carry the header and are audited.
pub(crate) async fn correlation_audit(
    State(audit): State<Arc<InMemoryAuditAdapter>>,
    request: Request,
    next: Next,
) -> Response {
    let correlation_id = correlation_id(request.headers());
    let audited = request.method() == Method::POST && request.uri().path() == "/calculations";
    let span = tracing::info_span!("request", %correlation_id);
    let mut response = next.run(request).instrument(span).await;
    if let Ok(value) = HeaderValue::try_from(correlation_id.as_str()) {
        response.headers_mut().insert(CORRELATION_ID.clone(), value);
    }
    if audited {
        let outcome = outcome(response.status());
        audit.record(&correlation_id, "calculation.create", outcome);
    }
    response
}

fn correlation_id(headers: &HeaderMap) -> String {
    let provided = headers
        .get(&CORRELATION_ID)
        .and_then(|value| value.to_str().ok());
    let accepted = provided.map(str::trim).filter(|id| is_safe(id));
    accepted.map_or_else(|| Uuid::now_v7().to_string(), str::to_owned)
}

fn is_safe(id: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte);
    (1..=128).contains(&id.len()) && id.bytes().all(allowed)
}

fn outcome(status: StatusCode) -> &'static str {
    match status.as_u16() {
        201 => "created",
        400 => "invalid_request",
        409 => "idempotency_conflict",
        422 => "calculation_rejected",
        500.. => "failed",
        _ => "completed",
    }
}
