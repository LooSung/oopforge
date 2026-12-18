#![allow(
    dead_code,
    clippy::expect_used,
    reason = "each test file uses some helpers; a failure fails the calling test"
)]

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::Value;
use tower::ServiceExt;

pub const CALCULATIONS: &str = "/api/v1/calculations";
pub const MEMORY: &str = "/api/v1/memory";
pub const ADDITIONS: &str = "/api/v1/memory/additions";

pub struct Reply {
    pub status: StatusCode,
    pub body: String,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).expect("a JSON body")
    }
}

/// The wiring `main` serves, on a fresh in-memory database.
pub async fn app() -> Router {
    let db = server::connect("sqlite::memory:")
        .await
        .expect("an in-memory database opens");
    server::compose(db)
}

pub async fn send(router: &Router, request: Request<Body>) -> Reply {
    let response = router
        .clone()
        .oneshot(request)
        .await
        .expect("the router is infallible");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("a readable body");
    let body = String::from_utf8(bytes.to_vec()).expect("a UTF-8 body");
    Reply { status, body }
}

pub fn post(uri: &str, body: &str) -> Request<Body> {
    request(Method::POST, uri, Some("application/json"), body)
}

pub fn get(uri: &str) -> Request<Body> {
    request(Method::GET, uri, None, "")
}

pub fn request(method: Method, uri: &str, content_type: Option<&str>, body: &str) -> Request<Body> {
    let builder = Request::builder().method(method).uri(uri);
    let builder = match content_type {
        Some(value) => builder.header("content-type", value),
        None => builder,
    };
    builder
        .body(Body::from(body.to_owned()))
        .expect("a valid request")
}
