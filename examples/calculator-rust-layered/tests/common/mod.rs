#![allow(dead_code)]

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::Value;
use tower::ServiceExt;

pub const CALCULATIONS: &str = "/api/v1/calculations";

pub async fn send(router: Router, request: Request<Body>) -> (StatusCode, String) {
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

pub fn json(body: &str) -> Value {
    serde_json::from_str(body).unwrap()
}

pub fn post(body: &str) -> Request<Body> {
    request(Method::POST, CALCULATIONS, Some("application/json"), body)
}

pub fn request(method: Method, uri: &str, content_type: Option<&str>, body: &str) -> Request<Body> {
    let builder = Request::builder().method(method).uri(uri);
    let builder = match content_type {
        Some(value) => builder.header("content-type", value),
        None => builder,
    };
    builder.body(Body::from(body.to_owned())).unwrap()
}
