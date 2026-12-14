mod common;

use axum::http::{Method, StatusCode};
use common::{CALCULATIONS, json, post, request, send};

const VALID_CALCULATION: &str = r#"{"operandA":8,"operator":"DIVIDE","operandB":2}"#;
const INVALID_REQUEST: &str = r#"{"code":"invalid_request","message":"The request is invalid."}"#;
const REJECTED: &str =
    r#"{"code":"calculation_rejected","message":"The calculation could not be performed."}"#;
const NOT_A_CALCULATION: &[&str] = &[
    r#"[8,"DIVIDE",2]"#,
    r#"{"operator":"ADD","operandB":3}"#,
    r#"{"operandA":null,"operator":"ADD","operandB":3}"#,
    r#"{"operandA":"8","operator":"ADD","operandB":3}"#,
    r#"{"operandA":8,"operandB":3}"#,
    r#"{"operandA":8,"operator":"MODULO","operandB":3}"#,
    "{",
    "",
];

#[tokio::test]
async fn answers_created_with_the_contract_fields_and_number_format() {
    let (status, body) = send(calculator::app(), post(VALID_CALCULATION)).await;

    assert_eq!(status, StatusCode::CREATED);
    let id = json(&body)["calculationId"].as_str().unwrap().to_owned();
    let expected = format!(
        r#"{{"calculationId":"{id}","operandA":8.0,"operator":"divide","operandB":2.0,"result":4.0}}"#
    );
    assert_eq!(body, expected);
}

#[tokio::test]
async fn rejects_a_body_that_is_not_a_calculation_object() {
    for body in NOT_A_CALCULATION {
        let reply = send(calculator::app(), post(body)).await;
        assert_eq!(
            reply,
            (StatusCode::BAD_REQUEST, INVALID_REQUEST.to_owned()),
            "{body}"
        );
    }
}

#[tokio::test]
async fn rejects_a_body_sent_without_the_json_content_type() {
    for content_type in [None, Some("text/plain")] {
        let built = request(Method::POST, CALCULATIONS, content_type, VALID_CALCULATION);

        let reply = send(calculator::app(), built).await;

        assert_eq!(
            reply,
            (StatusCode::BAD_REQUEST, INVALID_REQUEST.to_owned()),
            "{content_type:?}"
        );
    }
}

#[tokio::test]
async fn rejects_a_calculation_the_domain_refuses() {
    let bodies = [
        r#"{"operandA":1,"operator":"DIVIDE","operandB":0}"#,
        r#"{"operandA":1e308,"operator":"MULTIPLY","operandB":10}"#,
    ];
    for body in bodies {
        let reply = send(calculator::app(), post(body)).await;
        assert_eq!(
            reply,
            (StatusCode::UNPROCESSABLE_ENTITY, REJECTED.to_owned()),
            "{body}"
        );
    }
}

#[tokio::test]
async fn answers_a_negative_zero_operand_as_zero() {
    let body = r#"{"operandA":-0.0,"operator":"ADD","operandB":-0.0}"#;

    let (_, reply) = send(calculator::app(), post(body)).await;

    assert_eq!(json(&reply)["operandA"].to_string(), "0.0");
    assert_eq!(json(&reply)["result"].to_string(), "0.0");
}
