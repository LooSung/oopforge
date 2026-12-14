#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io;
use std::num::NonZeroUsize;
use std::sync::{Arc, Mutex};

use adapters::web;
use application::PortError;
use application::command::{Calculate, CalculateCommand, CalculateError};
use application::query::{CalculationHistory, HistorySummary};
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use domain::CalculationId;
use tower::ServiceExt;
use tracing::Subscriber;

const INTERNAL_ERROR: &str =
    r#"{"code":"internal_error","message":"The request could not be completed."}"#;

#[tokio::test]
async fn hides_unexpected_failure_details() {
    let (status, body) = send(Arc::new(PanickingCalculate), valid_calculation()).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, INTERNAL_ERROR);
}

#[tokio::test]
async fn hides_port_failure_details_on_both_sides_and_logs_the_cause() {
    let logs = CapturedLogs::default();
    let _subscriber = tracing::subscriber::set_default(logs.subscriber());
    let requests = [
        valid_calculation(),
        get("/api/v1/calculations/history"),
        get("/api/v1/calculations/00000000-0000-0000-0000-000000000000"),
    ];
    for request in requests {
        let uri = request.uri().to_string();
        let (status, body) = send(Arc::new(FailingPorts), request).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{uri}");
        assert_eq!(body, INTERNAL_ERROR, "{uri}");
    }
    let logged = logs.text();
    assert_eq!(logged.matches("ERROR").count(), 3, "{logged}");
    assert_eq!(logged.matches("cause=forced internal detail").count(), 3);
}

async fn send(calculate: Arc<dyn Calculate>, request: Request<Body>) -> (StatusCode, String) {
    let router = web::router(calculate, Arc::new(FailingPorts));
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn valid_calculation() -> Request<Body> {
    let body = Body::from(r#"{"operandA":2,"operator":"ADD","operandB":3}"#);
    let request = Request::post("/api/v1/calculations").header("content-type", "application/json");
    request.body(body).unwrap()
}

fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

struct PanickingCalculate;

impl Calculate for PanickingCalculate {
    fn handle(&self, _: CalculateCommand) -> Result<CalculationId, CalculateError> {
        panic!("forced internal detail")
    }
}

struct FailingPorts;

impl Calculate for FailingPorts {
    fn handle(&self, _: CalculateCommand) -> Result<CalculationId, CalculateError> {
        Err(failure().into())
    }
}

impl CalculationHistory for FailingPorts {
    fn list_recent(&self, _: NonZeroUsize) -> Result<Vec<HistorySummary>, PortError> {
        Err(failure())
    }

    fn find_by_id(&self, _: CalculationId) -> Result<Option<HistorySummary>, PortError> {
        Err(failure())
    }
}

fn failure() -> PortError {
    PortError::new("forced internal detail")
}

#[derive(Clone, Default)]
struct CapturedLogs(Arc<Mutex<Vec<u8>>>);

impl CapturedLogs {
    fn subscriber(&self) -> impl Subscriber + Send + Sync {
        let logs = self.clone();
        let writer = move || logs.clone();
        tracing_subscriber::fmt()
            .with_writer(writer)
            .with_ansi(false)
            .finish()
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

impl io::Write for CapturedLogs {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
