#![allow(
    clippy::unwrap_used,
    reason = "test helpers; a failure here fails the test that called it"
)]

//! The HTTP answer when the other feature fails, through this feature's own routes.
//! `server::compose` wires the real lookup, so this case needs a stand-in.

mod common;

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use common::{Failing, service};
use memory::CalculationResults;
use tower::ServiceExt;

const INTERNAL_ERROR: &str =
    r#"{"code":"internal_error","message":"The request could not be completed."}"#;

async fn add(results: impl CalculationResults + 'static) -> (StatusCode, String) {
    let state = Arc::new(service(results).await);
    let (routes, _document) = memory::http::routes()
        .with_state::<()>(state)
        .split_for_parts();
    let body = r#"{"calculationId":"00000000-0000-0000-0000-000000000001"}"#;
    let request = Request::post("/api/v1/memory/additions")
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let response = routes.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn a_failed_lookup_answers_500_and_not_404() {
    let (status, body) = add(Failing).await;

    assert_eq!(
        (status, body.as_str()),
        (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL_ERROR)
    );
}
