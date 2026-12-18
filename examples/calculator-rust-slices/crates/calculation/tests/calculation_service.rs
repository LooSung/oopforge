#![allow(
    clippy::unwrap_used,
    reason = "test helpers; a failure here fails the test that called it"
)]

//! The service on the real engine: SQLite in memory, through `sqlx`, the statements that ship.

use calculation::{CalculationError, CalculationService, prepare};
use domain::{CalculationId, Operator};
use store::Db;

async fn prepared() -> Db {
    let db = Db::connect("sqlite::memory:").await.unwrap();
    prepare(&db).await.unwrap();
    db
}

#[tokio::test]
async fn keeps_a_calculation_and_reads_every_column_back() {
    let service = CalculationService::new(prepared().await);

    let kept = service
        .calculate(8.0, Operator::Subtract, 2.5)
        .await
        .unwrap();
    let found = service.find(&kept.id()).await.unwrap().unwrap();

    assert_eq!(found, kept);
    assert_eq!(
        (found.operand_a(), found.operator(), found.operand_b()),
        (8.0, Operator::Subtract, 2.5)
    );
    assert_eq!(found.result(), 5.5);
}

#[tokio::test]
async fn finds_nothing_under_an_unknown_id() {
    let service = CalculationService::new(prepared().await);

    let found = service.find(&CalculationId::from(1)).await.unwrap();

    assert_eq!(found, None);
}

#[tokio::test]
async fn preparing_again_keeps_the_table_and_its_rows() {
    let db = prepared().await;
    let service = CalculationService::new(db.clone());
    let kept = service.calculate(1.0, Operator::Add, 2.0).await.unwrap();

    prepare(&db).await.unwrap();

    assert_eq!(service.find(&kept.id()).await.unwrap(), Some(kept));
}

#[tokio::test]
async fn rejects_a_domain_rule_before_any_statement() {
    let unprepared = Db::connect("sqlite::memory:").await.unwrap();
    let service = CalculationService::new(unprepared);

    let refused = service.calculate(1.0, Operator::Divide, 0.0).await;

    assert!(matches!(refused, Err(CalculationError::Rejected(_))));
}
