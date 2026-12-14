#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use axum::Router;
use axum::http::{Method, StatusCode};
use common::{CALCULATIONS, HISTORY, get, post, request, send};

const VALID_CALCULATION: &str = r#"{"operandA":8,"operator":"DIVIDE","operandB":2}"#;

async fn created_id(app: &Router, body: &str) -> String {
    let reply = send(app, post(body)).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{body}");
    let id = reply.json()["calculationId"].clone();
    id.as_str().expect("a calculationId").to_owned()
}

async fn listed_count(app: &Router, uri: &str) -> usize {
    let listed = send(app, get(uri)).await;
    let items = listed.json()["items"].clone();
    items.as_array().expect("an items array").len()
}

#[tokio::test]
async fn answers_the_command_with_the_id_only() {
    let app = app::compose();

    let reply = send(&app, post(VALID_CALCULATION)).await;

    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.header("content-type"), "application/json");
    let id = reply.json()["calculationId"].as_str().unwrap().to_owned();
    assert_eq!(reply.body, format!(r#"{{"calculationId":"{id}"}}"#));
}

#[tokio::test]
async fn answers_the_queries_with_the_kotlin_field_order() {
    let app = app::compose();
    let id = created_id(&app, VALID_CALCULATION).await;

    let found = send(&app, get(&format!("{CALCULATIONS}/{id}"))).await;
    let listed = send(&app, get(HISTORY)).await;

    let performed_at = found.json()["performedAt"].as_str().unwrap().to_owned();
    let entry = format!(
        r#"{{"calculationId":"{id}","operandA":8.0,"operandB":2.0,"operator":"divide","result":4.0,"performedAt":"{performed_at}"}}"#
    );
    assert_eq!((found.status, found.body), (StatusCode::OK, entry.clone()));
    assert_eq!(listed.body, format!(r#"{{"items":[{entry}]}}"#));
    assert_eq!(performed_at.len(), "2026-12-14T08:00:00.120Z".len());
    assert!(performed_at.ends_with('Z'));
}

#[tokio::test]
async fn keeps_the_last_of_duplicate_keys_ignores_unknown_fields_and_keeps_negative_zero() {
    let app = app::compose();
    let body = r#"{"operandA":1,"operandA":-0.0,"operator":"ADD","operandB":-0.0,"extra":true}"#;

    let id = created_id(&app, body).await;
    let found = send(&app, get(&format!("{CALCULATIONS}/{}", id.to_uppercase()))).await;

    assert_eq!(found.json()["calculationId"], id);
    assert_eq!(found.json()["operandA"].to_string(), "-0.0");
    assert_eq!(found.json()["result"].to_string(), "-0.0");
}

#[tokio::test]
async fn rejects_shapes_that_are_not_a_calculation_object() {
    let bodies = [
        r#"[8,"DIVIDE",2]"#,
        r#"{"operator":"DIVIDE","operandB":2}"#,
        r#"{"operandA":null,"operator":"DIVIDE","operandB":2}"#,
        r#"{"operandA":8,"operandB":2}"#,
        r#"{"operandA":"8","operator":"DIVIDE","operandB":2}"#,
        r#"{"operandA":8,"operator":0,"operandB":2}"#,
        r#"{"operandA":1e999,"operator":"DIVIDE","operandB":2}"#,
        r#"{"operandA":8,"operator":"DIVIDE","operandB":2} trailing"#,
        "{",
    ];
    let app = app::compose();
    for body in bodies {
        let reply = send(&app, post(body)).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(reply.json()["code"], "invalid_request", "{body}");
    }
    assert_eq!(listed_count(&app, HISTORY).await, 0);
}

#[tokio::test]
async fn rejects_a_body_without_the_json_type_or_past_the_two_mebibyte_limit() {
    let app = app::compose();
    let padded = format!("{VALID_CALCULATION}{}", " ".repeat(3 << 20));
    let sent_as =
        |content_type| request(Method::POST, CALCULATIONS, content_type, VALID_CALCULATION);

    let requests = [sent_as(None), sent_as(Some("text/plain")), post(&padded)];
    for built in requests {
        let reply = send(&app, built).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        assert_eq!(reply.json()["code"], "invalid_request");
    }
}

#[tokio::test]
async fn rejects_a_calculation_the_domain_refuses_and_records_nothing() {
    let app = app::compose();
    let bodies = [
        r#"{"operandA":1,"operator":"DIVIDE","operandB":0}"#,
        r#"{"operandA":1e308,"operator":"MULTIPLY","operandB":10}"#,
    ];
    for body in bodies {
        let reply = send(&app, post(body)).await;
        assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(reply.json()["code"], "calculation_rejected", "{body}");
    }
    assert_eq!(listed_count(&app, HISTORY).await, 0);
}

#[tokio::test]
async fn lists_the_most_recent_up_to_the_limit_which_defaults_to_twenty() {
    let app = app::compose();
    let mut ids = Vec::new();
    for _ in 0..21 {
        ids.push(created_id(&app, VALID_CALCULATION).await);
    }

    let newest_two = send(&app, get(&format!("{HISTORY}?limit=2"))).await;

    assert_eq!(newest_two.json()["items"][0]["calculationId"], ids[20]);
    assert_eq!(newest_two.json()["items"][1]["calculationId"], ids[19]);
    assert_eq!(listed_count(&app, &format!("{HISTORY}?limit=2")).await, 2);
    assert_eq!(listed_count(&app, HISTORY).await, 20);
    assert_eq!(listed_count(&app, &format!("{HISTORY}?limit=50")).await, 21);
}

#[tokio::test]
async fn rejects_a_limit_that_is_not_a_positive_integer() {
    let app = app::compose();
    for limit in ["0", "-1", "abc", "1.5", ""] {
        let reply = send(&app, get(&format!("{HISTORY}?limit={limit}"))).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "limit={limit}");
        assert_eq!(reply.json()["code"], "invalid_request", "limit={limit}");
    }
}

#[tokio::test]
async fn answers_an_unknown_id_and_a_malformed_one_differently() {
    let app = app::compose();
    let unknown = format!("{CALCULATIONS}/00000000-0000-0000-0000-000000000000");

    let missing = send(&app, get(&unknown)).await;
    let malformed = send(&app, get(&format!("{CALCULATIONS}/nope"))).await;
    let not_utf8 = send(&app, get(&format!("{CALCULATIONS}/%FF"))).await;

    assert_eq!(
        (missing.status, missing.body.as_str()),
        (StatusCode::NOT_FOUND, "")
    );
    for reply in [malformed, not_utf8] {
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        assert_eq!(reply.json()["code"], "invalid_request");
    }
}

#[tokio::test]
async fn keeps_axum_answers_for_an_unknown_path_or_method() {
    let app = app::compose();

    let not_found = send(&app, get("/nope")).await;
    let not_allowed = send(&app, get(CALCULATIONS)).await;

    assert_eq!(
        (not_found.status, not_found.body.as_str()),
        (StatusCode::NOT_FOUND, "")
    );
    assert_eq!(
        (not_allowed.status, not_allowed.body.as_str()),
        (StatusCode::METHOD_NOT_ALLOWED, "")
    );
}

#[tokio::test]
async fn serves_the_open_api_document() {
    let reply = send(&app::compose(), get("/v3/api-docs")).await;

    assert_eq!(reply.status, StatusCode::OK);
    let paths = reply.json()["paths"].clone();
    let by_id = format!("{CALCULATIONS}/{{calculationId}}");
    let operations = [
        (CALCULATIONS, "post", "201 400 422 500"),
        (HISTORY, "get", "200 400 500"),
        (by_id.as_str(), "get", "200 400 404 500"),
    ];
    for (path, method, statuses) in operations {
        for status in statuses.split(' ') {
            let response = &paths[path][method]["responses"][status];
            assert!(response.is_object(), "{method} {path} {status}");
        }
    }
}
