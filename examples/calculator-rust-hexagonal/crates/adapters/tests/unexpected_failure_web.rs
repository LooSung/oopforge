#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io;
use std::sync::{Arc, Mutex};

use adapters::audit::InMemoryAuditAdapter;
use adapters::web;
use application::required::{CalculationRepository, OutboxMessage, PortError};
use application::service::{CalculateService, SynchronousDomainEventDispatcher};
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use domain::{Calculation, CalculationId};
use tower::ServiceExt;
use tracing::Subscriber;

const INTERNAL_ERROR: &str =
    r#"{"code":"internal_error","message":"The request could not be completed."}"#;

#[tokio::test]
async fn hides_unexpected_failure_details() {
    let audit = Arc::new(InMemoryAuditAdapter::default());

    let (status, correlated, body) = post(PanickingRepository, &audit).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(correlated);
    assert_eq!(body, INTERNAL_ERROR);
    assert!(!body.contains("forced internal detail"));
    assert_eq!(audit.entries()[0].outcome(), "failed");
}

#[tokio::test]
async fn hides_port_failure_details_and_logs_the_cause() {
    let logs = CapturedLogs::default();
    let _subscriber = tracing::subscriber::set_default(logs.subscriber());
    let audit = Arc::new(InMemoryAuditAdapter::default());

    let (status, correlated, body) = post(FailingRepository, &audit).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(correlated);
    assert_eq!(body, INTERNAL_ERROR);
    let logged = logs.text();
    let cause_line =
        |line: &str| line.contains("ERROR") && line.contains("cause=forced internal detail");
    assert!(logged.lines().any(cause_line), "{logged}");
}

async fn post(
    repository: impl CalculationRepository + 'static,
    audit: &Arc<InMemoryAuditAdapter>,
) -> (StatusCode, bool, String) {
    let router = web::router(service(repository), audit.clone());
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

fn service(repository: impl CalculationRepository + 'static) -> Arc<CalculateService> {
    let dispatcher = Arc::new(SynchronousDomainEventDispatcher::new(Vec::new()));
    Arc::new(CalculateService::new(Arc::new(repository), dispatcher))
}

struct PanickingRepository;

impl CalculationRepository for PanickingRepository {
    fn save(&self, _: Calculation, _: Vec<OutboxMessage>) -> Result<(), PortError> {
        panic!("forced internal detail")
    }

    fn find_by_id(&self, _: CalculationId) -> Result<Option<Calculation>, PortError> {
        Ok(None)
    }
}

struct FailingRepository;

impl CalculationRepository for FailingRepository {
    fn save(&self, _: Calculation, _: Vec<OutboxMessage>) -> Result<(), PortError> {
        Err(PortError::new("forced internal detail"))
    }

    fn find_by_id(&self, _: CalculationId) -> Result<Option<Calculation>, PortError> {
        Ok(None)
    }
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
