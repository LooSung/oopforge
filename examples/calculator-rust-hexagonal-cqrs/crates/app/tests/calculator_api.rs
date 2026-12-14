mod common;

use axum::http::StatusCode;
use common::{HISTORY, get, post, send};

#[tokio::test]
async fn command_creates_then_query_returns_history() {
    let app = app::compose();

    let created = send(
        &app,
        post(r#"{"operandA":2,"operator":"ADD","operandB":3}"#),
    )
    .await;
    let listed = send(&app, get(HISTORY)).await;

    assert_eq!(created.status, StatusCode::CREATED);
    assert!(created.json()["calculationId"].is_string());
    assert_eq!(listed.status, StatusCode::OK);
    assert_eq!(listed.json()["items"][0]["result"], 5.0);
    assert_eq!(listed.json()["items"][0]["operator"], "add");
}
