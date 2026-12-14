mod common;

use std::sync::Arc;

use axum::http::StatusCode;
use calculator::controller;
use calculator::domain::{Calculation, CalculationId};
use calculator::repository::CalculationRepository;
use calculator::service::CalculatorService;
use common::{post, send};

const INTERNAL_ERROR: &str =
    r#"{"code":"internal_error","message":"The request could not be completed."}"#;

struct PanickingRepository;

impl CalculationRepository for PanickingRepository {
    fn save(&self, _: Calculation) {
        panic!("forced internal detail")
    }

    fn find_by_id(&self, _: CalculationId) -> Option<Calculation> {
        None
    }
}

#[tokio::test]
async fn hides_unexpected_failure_details() {
    let service = CalculatorService::new(Arc::new(PanickingRepository));
    let router = controller::router(Arc::new(service));
    let body = r#"{"operandA":2,"operator":"ADD","operandB":3}"#;

    let reply = send(router, post(body)).await;

    assert_eq!(
        reply,
        (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL_ERROR.to_owned())
    );
}
