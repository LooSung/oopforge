mod common;

use adapters::messaging::OutboxConsumer;
use app::CalculatorApp;
use axum::http::StatusCode;
use common::{post, send};
use serde_json::Value;

#[tokio::test]
async fn relays_version_one_payload_and_deduplicates_duplicate_delivery() {
    let app = CalculatorApp::compose();
    let created = perform_calculation(&app).await;

    let message = app.outbox().unpublished().unwrap()[0].clone();
    let payload = message.payload().clone();
    assert_eq!(payload.schema_version(), 1);
    assert_eq!(payload.result(), 32.0);
    assert_eq!(message.event_type(), "CalculationPerformedV1");
    assert_eq!(message.aggregate_id(), created["calculationId"]);

    app.relay().relay().unwrap();
    app.consumer().consume(&message).unwrap();

    assert_eq!(app.consumer().effects(), [payload]);
    assert!(app.outbox().published_at(message.id()).unwrap().is_some());
}

async fn perform_calculation(app: &CalculatorApp) -> Value {
    let body = r#"{"operandA":8,"operator":"MULTIPLY","operandB":4}"#;
    let reply = send(app.router(), post(body, &[])).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.json()["operator"], "multiply");
    assert_eq!(reply.json()["result"], 32.0);
    reply.json()
}
