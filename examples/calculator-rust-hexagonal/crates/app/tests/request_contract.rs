mod common;

use app::CalculatorApp;
use axum::http::{HeaderValue, Method, StatusCode};
use common::{Reply, post, request, send};
use uuid::Uuid;

const VALID_CALCULATION: &str = r#"{"operandA":8,"operator":"DIVIDE","operandB":2}"#;

async fn calculate(body: &str, headers: &[(&str, &str)]) -> Reply {
    send(CalculatorApp::compose().router(), post(body, headers)).await
}

#[tokio::test]
async fn answers_with_the_kotlin_fields_and_number_format() {
    let reply = calculate(VALID_CALCULATION, &[]).await;

    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.header("content-type"), "application/json");
    let id = reply.json()["calculationId"].as_str().unwrap().to_owned();
    let expected = format!(
        r#"{{"calculationId":"{id}","operandA":8.0,"operator":"divide","operandB":2.0,"result":4.0}}"#
    );
    assert_eq!(reply.body, expected);
}

#[tokio::test]
async fn rejects_shapes_that_are_not_a_calculation_object() {
    let bodies = [
        r#"[8,"DIVIDE",2]"#,
        r#"{"operandA":"8","operator":"DIVIDE","operandB":2}"#,
        r#"{"operandA":8,"operator":0,"operandB":2}"#,
        r#"{"operandA":8,"operator":"divide","operandB":2}"#,
        r#"{"operandA":null,"operator":"DIVIDE","operandB":2}"#,
        r#"{"operandA":1e999,"operator":"DIVIDE","operandB":2}"#,
        r#"{"operandA":8,"operator":"DIVIDE","operandB":2} trailing"#,
        "{",
        "",
    ];
    for body in bodies {
        let reply = calculate(body, &[]).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(reply.json()["code"], "invalid_request", "{body}");
    }
}

#[tokio::test]
async fn rejects_a_body_sent_without_the_json_content_type() {
    for content_type in [None, Some("text/plain")] {
        let built = request(
            Method::POST,
            "/calculations",
            content_type,
            VALID_CALCULATION,
        );
        let reply = send(CalculatorApp::compose().router(), built).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{content_type:?}");
        assert_eq!(reply.json()["code"], "invalid_request");
    }
}

#[tokio::test]
async fn rejects_a_valid_calculation_padded_past_the_two_mebibyte_limit() {
    let padded = |mebibytes: usize| format!("{VALID_CALCULATION}{}", " ".repeat(mebibytes << 20));

    let under_limit = calculate(&padded(1), &[]).await;
    let over_limit = calculate(&padded(3), &[]).await;

    assert_eq!(under_limit.status, StatusCode::CREATED);
    assert_eq!(over_limit.status, StatusCode::BAD_REQUEST);
    assert_eq!(over_limit.json()["code"], "invalid_request");
}

#[tokio::test]
async fn keeps_the_last_of_duplicate_keys_and_ignores_unknown_fields() {
    let body = r#"{"operandA":1,"operandA":8,"operator":"DIVIDE","operandB":2,"extra":true}"#;

    let reply = calculate(body, &[]).await;

    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.json()["operandA"], 8.0);
}

#[tokio::test]
async fn answers_negative_zero_as_zero_and_replays_it_as_the_same_request() {
    let app = CalculatorApp::compose();
    let key = [("idempotency-key", "negative-zero")];
    let negative = post(
        r#"{"operandA":-0.0,"operator":"ADD","operandB":-0.0}"#,
        &key,
    );
    let positive = post(r#"{"operandA":0,"operator":"ADD","operandB":0}"#, &key);

    let first = send(app.router(), negative).await;
    let replay = send(app.router(), positive).await;

    assert_eq!(first.json()["operandA"].to_string(), "0.0");
    assert_eq!(first.json()["result"].to_string(), "0.0");
    assert_eq!(
        (replay.status, replay.body),
        (StatusCode::CREATED, first.body)
    );
}

#[tokio::test]
async fn rejects_an_overflowing_result() {
    let reply = calculate(
        r#"{"operandA":1e308,"operator":"MULTIPLY","operandB":10}"#,
        &[],
    )
    .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json()["code"], "calculation_rejected");
}

#[tokio::test]
async fn rejects_a_blank_or_oversized_idempotency_key() {
    let at_limit = "k".repeat(200);
    let over_limit = "k".repeat(201);
    let cases = [
        ("", 400),
        ("   ", 400),
        (at_limit.as_str(), 201),
        (over_limit.as_str(), 400),
    ];
    for (key, status) in cases {
        let reply = calculate(VALID_CALCULATION, &[("idempotency-key", key)]).await;
        assert_eq!(reply.status.as_u16(), status, "key of {} bytes", key.len());
    }
}

#[tokio::test]
async fn rejects_a_non_ascii_idempotency_key() {
    let mut built = post(VALID_CALCULATION, &[]);
    let latin_bytes = HeaderValue::from_bytes("caf\u{e9}".as_bytes()).unwrap();
    built.headers_mut().insert("idempotency-key", latin_bytes);

    let reply = send(CalculatorApp::compose().router(), built).await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn trims_a_padded_correlation_id_and_replaces_an_unsafe_one() {
    let padded = calculate(VALID_CALCULATION, &[("x-correlation-id", "  padded-id  ")]).await;
    let unsafe_id = calculate(VALID_CALCULATION, &[("x-correlation-id", "has space")]).await;
    let too_long = calculate(VALID_CALCULATION, &[("x-correlation-id", &"a".repeat(129))]).await;

    assert_eq!(padded.header("x-correlation-id"), "padded-id");
    assert!(Uuid::parse_str(unsafe_id.header("x-correlation-id")).is_ok());
    assert!(Uuid::parse_str(too_long.header("x-correlation-id")).is_ok());
}

#[tokio::test]
async fn keeps_axum_answers_for_an_unknown_path_or_method() {
    let unknown_path = request(Method::GET, "/nope", None, "");
    let unknown_method = request(Method::GET, "/calculations", None, "");

    let not_found = send(CalculatorApp::compose().router(), unknown_path).await;
    let not_allowed = send(CalculatorApp::compose().router(), unknown_method).await;

    assert_eq!(not_found.status, StatusCode::NOT_FOUND);
    assert_eq!(not_allowed.status, StatusCode::METHOD_NOT_ALLOWED);
    assert!(not_found.headers.contains_key("x-correlation-id"));
}

#[tokio::test]
async fn serves_the_open_api_document() {
    let docs = request(Method::GET, "/v3/api-docs", None, "");

    let reply = send(CalculatorApp::compose().router(), docs).await;

    assert_eq!(reply.status, StatusCode::OK);
    let operation = &reply.json()["paths"]["/calculations"]["post"];
    assert!(operation["requestBody"].is_object());
    for status in ["201", "400", "409", "422", "500"] {
        assert!(operation["responses"][status].is_object(), "{status}");
    }
}
