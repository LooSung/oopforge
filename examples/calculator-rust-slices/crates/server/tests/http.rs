#![allow(
    clippy::expect_used,
    reason = "test helpers; a failure here fails the test that called it"
)]

//! The served contract, through `compose` on the real engine.

mod common;

use axum::Router;
use axum::http::{Method, StatusCode};
use common::{ADDITIONS, CALCULATIONS, MEMORY, Reply, app, get, post, request, send};

const VALID_CALCULATION: &str = r#"{"operandA":8,"operator":"DIVIDE","operandB":2}"#;
const UNKNOWN_ID: &str = "00000000-0000-0000-0000-000000000000";

async fn created_id(app: &Router, body: &str) -> String {
    let reply = send(app, post(CALCULATIONS, body)).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{body}");
    let id = reply.json()["calculationId"].clone();
    id.as_str().expect("a calculationId").to_owned()
}

async fn add_to_memory(app: &Router, id: &str) -> Reply {
    let body = format!(r#"{{"calculationId":"{id}"}}"#);
    send(app, post(ADDITIONS, &body)).await
}

#[tokio::test]
async fn reads_a_kept_calculation_back() {
    let app = app().await;
    let id = created_id(&app, VALID_CALCULATION).await;

    let found = send(&app, get(&format!("{CALCULATIONS}/{id}"))).await;

    let expected = format!(
        r#"{{"calculationId":"{id}","operandA":8.0,"operator":"divide","operandB":2.0,"result":4.0}}"#
    );
    assert_eq!((found.status, found.body), (StatusCode::OK, expected));
}

#[tokio::test]
async fn adds_a_kept_calculation_to_the_memory_and_recalls_it() {
    let app = app().await;
    let id = created_id(&app, VALID_CALCULATION).await;

    let empty = send(&app, get(MEMORY)).await;
    add_to_memory(&app, &id).await;
    let added = add_to_memory(&app, &id.to_uppercase()).await;
    let recalled = send(&app, get(MEMORY)).await;

    assert_eq!(empty.body, r#"{"value":null}"#);
    assert_eq!(
        (added.status, added.body.as_str()),
        (StatusCode::OK, r#"{"value":8.0}"#)
    );
    assert_eq!(recalled.body, r#"{"value":8.0}"#);
}

#[tokio::test]
async fn answers_negative_zero_as_zero() {
    let app = app().await;
    let body = r#"{"operandA":-0.0,"operator":"ADD","operandB":-0.0}"#;

    let reply = send(&app, post(CALCULATIONS, body)).await;

    assert_eq!(reply.json()["operandA"].to_string(), "0.0");
    assert_eq!(reply.json()["result"].to_string(), "0.0");
}

#[tokio::test]
async fn an_unknown_calculation_answers_404_for_a_read_and_for_m_plus() {
    let app = app().await;

    let read = send(&app, get(&format!("{CALCULATIONS}/{UNKNOWN_ID}"))).await;
    let added = add_to_memory(&app, UNKNOWN_ID).await;

    for reply in [read, added] {
        assert_eq!(reply.status, StatusCode::NOT_FOUND);
        assert_eq!(reply.json()["code"], "calculation_not_found");
    }
    assert_eq!(send(&app, get(MEMORY)).await.body, r#"{"value":null}"#);
}

#[tokio::test]
async fn rejects_a_body_that_is_not_a_calculation_object() {
    let app = app().await;
    let bodies = [
        r#"[8,"DIVIDE",2]"#,
        r#"{"operandA":"8","operator":"DIVIDE","operandB":2}"#,
        r#"{"operandA":8,"operator":"divide","operandB":2}"#,
        r#"{"operandA":1e999,"operator":"DIVIDE","operandB":2}"#,
        "{",
    ];
    for body in bodies {
        let reply = send(&app, post(CALCULATIONS, body)).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(reply.json()["code"], "invalid_request", "{body}");
    }
}

#[tokio::test]
async fn rejects_a_body_sent_without_the_json_content_type() {
    let app = app().await;
    for content_type in [None, Some("text/plain")] {
        let built = request(Method::POST, CALCULATIONS, content_type, VALID_CALCULATION);
        let reply = send(&app, built).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{content_type:?}");
        assert_eq!(reply.json()["code"], "invalid_request");
    }
}

#[tokio::test]
async fn rejects_an_id_that_is_not_a_uuid_including_a_segment_that_is_not_utf8() {
    let app = app().await;
    let replies = [
        send(&app, get(&format!("{CALCULATIONS}/nope"))).await,
        send(&app, get(&format!("{CALCULATIONS}/%FF"))).await,
        add_to_memory(&app, "nope").await,
        send(&app, post(ADDITIONS, "[]")).await,
    ];
    for reply in replies {
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.body);
        assert_eq!(reply.json()["code"], "invalid_request");
    }
}

#[tokio::test]
async fn rejects_a_calculation_the_domain_refuses() {
    let app = app().await;
    let body = r#"{"operandA":1,"operator":"DIVIDE","operandB":0}"#;

    let reply = send(&app, post(CALCULATIONS, body)).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json()["code"], "calculation_rejected");
}

#[tokio::test]
async fn keeps_axum_answers_for_an_unknown_path_or_method() {
    let app = app().await;

    let not_found = send(&app, get("/nope")).await;
    let not_allowed = send(&app, get(CALCULATIONS)).await;

    assert_eq!(
        (not_found.status, not_found.body.as_str()),
        (StatusCode::NOT_FOUND, "")
    );
    assert_eq!(not_allowed.status, StatusCode::METHOD_NOT_ALLOWED);
}
