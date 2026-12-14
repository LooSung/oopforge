#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use adapters::audit::InMemoryAuditAdapter;
use adapters::web;
use application::provided::{Calculate, CalculateCommand, CalculateError, CalculationResult};
use application::required::PortError;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

const INTERNAL_ERROR: &str =
    r#"{"code":"internal_error","message":"The request could not be completed."}"#;

#[tokio::test]
async fn hides_unexpected_failure_details() {
    let audit = Arc::new(InMemoryAuditAdapter::default());

    let (status, correlated, body) = post(Arc::new(PanickingCalculate), &audit).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(correlated);
    assert_eq!(body, INTERNAL_ERROR);
    assert!(!body.contains("forced internal detail"));
    assert_eq!(audit.entries()[0].outcome(), "failed");
}

#[tokio::test]
async fn hides_port_failure_details() {
    let audit = Arc::new(InMemoryAuditAdapter::default());

    let (status, correlated, body) = post(Arc::new(FailingCalculate), &audit).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(correlated);
    assert_eq!(body, INTERNAL_ERROR);
}

async fn post(
    calculate: Arc<dyn Calculate>,
    audit: &Arc<InMemoryAuditAdapter>,
) -> (StatusCode, bool, String) {
    let router = web::router(calculate, audit.clone());
    let response = router.oneshot(valid_calculation()).await.unwrap();
    let status = response.status();
    let correlated = response.headers().contains_key("x-correlation-id");
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body = String::from_utf8(bytes.to_vec()).unwrap();
    (status, correlated, body)
}

fn valid_calculation() -> Request<Body> {
    let body = Body::from(r#"{"operandA":2,"operator":"ADD","operandB":3}"#);
    let request = Request::post("/calculations").header("content-type", "application/json");
    request.body(body).unwrap()
}

struct PanickingCalculate;

impl Calculate for PanickingCalculate {
    fn handle(&self, _: CalculateCommand) -> Result<CalculationResult, CalculateError> {
        panic!("forced internal detail")
    }
}

struct FailingCalculate;

impl Calculate for FailingCalculate {
    fn handle(&self, _: CalculateCommand) -> Result<CalculationResult, CalculateError> {
        Err(PortError::new("forced internal detail").into())
    }
}
