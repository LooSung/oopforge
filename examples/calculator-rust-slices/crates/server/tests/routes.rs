#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test helpers; a failure here fails the test that called it"
)]

//! One route table: every operation the document lists is served, and the served document
//! is `openapi()`, which builds without a database.

mod common;

use axum::http::{Method, StatusCode};
use common::{app, request, send};
use serde_json::Value;

const METHODS: [&str; 8] = [
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];

/// Each `(method, path)` in the document; a `{param}` becomes `x`, which no handler parses.
fn operations(document: &Value) -> Vec<(Method, String)> {
    let paths = document["paths"].as_object().expect("a paths object");
    let mut found = Vec::new();
    for (path, item) in paths {
        let item = item.as_object().expect("a path item");
        for method in METHODS.iter().filter(|method| item.contains_key(**method)) {
            let method = Method::from_bytes(method.to_uppercase().as_bytes()).unwrap();
            found.push((method, with_placeholders(path)));
        }
    }
    found
}

fn with_placeholders(path: &str) -> String {
    let segments = path
        .split('/')
        .map(|segment| match segment.starts_with('{') {
            true => "x",
            false => segment,
        });
    segments.collect::<Vec<_>>().join("/")
}

#[tokio::test]
async fn every_documented_operation_is_routed() {
    let app = app().await;
    let document = serde_json::to_value(server::openapi()).unwrap();
    let operations = operations(&document);

    assert_eq!(operations.len(), 4, "{operations:?}");
    for (method, uri) in operations {
        let reply = send(&app, request(method.clone(), &uri, None, "")).await;
        let unrouted = [StatusCode::NOT_FOUND, StatusCode::METHOD_NOT_ALLOWED];
        assert!(
            !unrouted.contains(&reply.status),
            "{method} {uri}: {}",
            reply.status
        );
    }
}

#[tokio::test]
async fn serves_the_same_document_that_openapi_builds() {
    let app = app().await;

    let served = send(&app, request(Method::GET, "/v3/api-docs", None, "")).await;

    assert_eq!(served.status, StatusCode::OK);
    assert_eq!(
        served.json(),
        serde_json::to_value(server::openapi()).unwrap()
    );
}

#[test]
fn the_document_names_this_service() {
    let document = serde_json::to_value(server::openapi()).unwrap();

    assert_eq!(document["info"]["title"], "calculator");
}
