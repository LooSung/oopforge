#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use adapters::audit::AuditEntry;
use app::CalculatorApp;
use axum::http::StatusCode;
use common::{Reply, post, send};
use uuid::Uuid;

const VALID_CALCULATION: &str = r#"{"operandA":2,"operator":"ADD","operandB":3}"#;
const CALCULATION_WITH_SECRET: &str =
    r#"{"operandA":2,"operator":"ADD","operandB":3,"secret":"body-secret"}"#;
const CONFLICT_MESSAGE: &str = "The idempotency key was already used for a different request.";
const REJECTED_MESSAGE: &str = "The calculation could not be performed.";

#[tokio::test]
async fn rejects_invalid_input_with_safe_json() {
    let app = CalculatorApp::compose();

    let reply = calculate(&app, r#"{"operandA":1,"operandB":2}"#, &[]).await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert!(reply.headers.contains_key("x-correlation-id"));
    assert_eq!(reply.json()["code"], "invalid_request");
    assert_eq!(reply.json()["message"], "The request is invalid.");
    assert!(!reply.body.contains("missing field") && !reply.body.contains("operator"));
}

#[tokio::test]
async fn replays_the_exact_first_result_without_another_outbox_row() {
    let app = CalculatorApp::compose();
    let initial_outbox_rows = outbox_rows(&app);
    let key = Uuid::now_v7().to_string();
    let first_body = r#"{"operandA":6,"operator":"DIVIDE","operandB":2}"#;
    let normalized_same_body = r#"{"operandB":2.0,"operator":"DIVIDE","operandA":6.0}"#;

    let first = created(&app, &key, first_body).await;
    let duplicate = created(&app, &key, normalized_same_body).await;

    assert_eq!(duplicate.body, first.body);
    assert_eq!(outbox_rows(&app), initial_outbox_rows + 1);
}

#[tokio::test]
async fn rejects_an_idempotency_key_reused_for_different_input() {
    let app = CalculatorApp::compose();
    let initial_outbox_rows = outbox_rows(&app);
    let key = Uuid::now_v7().to_string();
    let add = r#"{"operandA":4,"operator":"ADD","operandB":2}"#;
    let multiply = r#"{"operandA":4,"operator":"MULTIPLY","operandB":2}"#;
    created(&app, &key, add).await;

    let reply = calculate(&app, multiply, &[("idempotency-key", &key)]).await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(reply.json()["code"], "idempotency_conflict");
    assert_eq!(reply.json()["message"], CONFLICT_MESSAGE);
    assert_eq!(outbox_rows(&app), initial_outbox_rows + 1);
}

#[tokio::test]
async fn returns_a_safe_domain_error_for_division_by_zero() {
    let app = CalculatorApp::compose();
    let initial_outbox_rows = outbox_rows(&app);
    let division_by_zero = r#"{"operandA":1,"operator":"DIVIDE","operandB":0}"#;

    let reply = calculate(&app, division_by_zero, &[]).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json()["code"], "calculation_rejected");
    assert_eq!(reply.json()["message"], REJECTED_MESSAGE);
    assert!(!reply.body.contains("division by zero") && !reply.body.contains("DivisionByZero"));
    assert_eq!(outbox_rows(&app), initial_outbox_rows);
}

#[tokio::test]
async fn generates_and_echoes_a_correlation_id() {
    let reply = calculate(&CalculatorApp::compose(), VALID_CALCULATION, &[]).await;

    assert_eq!(reply.status, StatusCode::CREATED);
    assert!(Uuid::parse_str(reply.header("x-correlation-id")).is_ok());
}

#[tokio::test]
async fn echoes_a_provided_correlation_id() {
    let headers = [("x-correlation-id", "client-request-123")];

    let reply = calculate(&CalculatorApp::compose(), VALID_CALCULATION, &headers).await;

    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.header("x-correlation-id"), "client-request-123");
}

#[tokio::test]
async fn audit_contains_only_safe_fields() {
    let app = CalculatorApp::compose();
    let correlation_id = format!("safe-audit-{}", Uuid::now_v7());
    let headers = [
        ("x-correlation-id", correlation_id.as_str()),
        ("authorization", "Bearer authorization-secret"),
        ("x-api-key", "api-key-secret"),
    ];

    let reply = calculate(&app, CALCULATION_WITH_SECRET, &headers).await;

    assert_eq!(reply.status, StatusCode::CREATED);
    let entry = audit_entry(&app, &correlation_id);
    assert_eq!(entry.action(), "calculation.create");
    assert_eq!(entry.outcome(), "created");
    let printed = format!("{entry:?}");
    for secret in ["authorization-secret", "api-key-secret", "body-secret"] {
        assert!(!printed.contains(secret), "{printed}");
    }
}

async fn calculate(app: &CalculatorApp, body: &str, headers: &[(&str, &str)]) -> Reply {
    send(app.router(), post(body, headers)).await
}

async fn created(app: &CalculatorApp, key: &str, body: &str) -> Reply {
    let reply = calculate(app, body, &[("idempotency-key", key)]).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply
}

fn outbox_rows(app: &CalculatorApp) -> usize {
    app.outbox().unpublished().expect("a readable outbox").len()
}

fn audit_entry(app: &CalculatorApp, correlation_id: &str) -> AuditEntry {
    let entries = app.audit().entries();
    let entry = entries
        .into_iter()
        .find(|entry| entry.correlation_id() == correlation_id);
    entry.expect("an audit entry for the correlation ID")
}
