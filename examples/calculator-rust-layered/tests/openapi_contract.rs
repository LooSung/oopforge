mod common;

use axum::http::{Method, StatusCode};
use common::{CALCULATIONS, json, request, send};

#[tokio::test]
async fn open_api_docs_available() {
    let docs = request(Method::GET, "/v3/api-docs", None, "");

    let (status, body) = send(calculator::app(), docs).await;

    assert_eq!(status, StatusCode::OK);
    let document = json(&body);
    assert!(document["openapi"].is_string());
    let operation = &document["paths"][CALCULATIONS]["post"];
    assert!(operation["requestBody"].is_object());
    let responses = operation["responses"].as_object().unwrap();
    let statuses: Vec<&String> = responses.keys().collect();
    assert_eq!(statuses, ["201", "400", "422", "500"]);
}
