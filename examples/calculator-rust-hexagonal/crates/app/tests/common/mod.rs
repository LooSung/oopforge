#![allow(dead_code, clippy::expect_used)]

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use serde_json::Value;
use tower::ServiceExt;

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: String,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).expect("a JSON body")
    }

    pub fn header(&self, name: &str) -> &str {
        self.headers[name].to_str().expect("a visible ASCII header")
    }
}

pub async fn send(router: Router, request: Request<Body>) -> Reply {
    let response = router
        .oneshot(request)
        .await
        .expect("the router is infallible");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("a readable body");
    let body = String::from_utf8(bytes.to_vec()).expect("a UTF-8 body");
    Reply {
        status,
        headers,
        body,
    }
}

pub fn post(body: &str, headers: &[(&str, &str)]) -> Request<Body> {
    let builder = Request::post("/calculations").header("content-type", "application/json");
    let builder = headers.iter().fold(builder, |builder, (name, value)| {
        builder.header(*name, *value)
    });
    builder
        .body(Body::from(body.to_owned()))
        .expect("a valid request")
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
