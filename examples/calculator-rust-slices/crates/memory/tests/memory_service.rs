//! The service on the real engine: SQLite in memory, through `sqlx`, the statements that ship.

mod common;

use std::sync::Arc;

use common::{Failing, Fixed, prepared, service};
use domain::{CalculationId, DomainError, Register};
use memory::{LookupFailed, MemoryError, MemoryService, prepare};

fn any_id() -> CalculationId {
    CalculationId::from(1)
}

#[tokio::test]
async fn adds_each_result_to_the_register() {
    let memory = service(Fixed(Some(2.5))).await;

    let first = memory.add(&any_id()).await.unwrap();
    let second = memory.add(&any_id()).await.unwrap();

    assert_eq!(
        (first, second),
        (Register::Holding(2.5), Register::Holding(5.0))
    );
    assert_eq!(memory.recall().await.unwrap(), Register::Holding(5.0));
}

#[tokio::test]
async fn an_unknown_calculation_changes_nothing() {
    let memory = service(Fixed(None)).await;

    let refused = memory.add(&any_id()).await;

    assert_eq!(refused, Err(MemoryError::CalculationNotFound));
    assert_eq!(memory.recall().await.unwrap(), Register::Empty);
}

#[tokio::test]
async fn a_failed_lookup_stays_a_failure_and_never_becomes_not_found() {
    let memory = service(Failing).await;

    let failed = memory.add(&any_id()).await;

    assert_eq!(failed, Err(MemoryError::Lookup(LookupFailed)));
}

#[tokio::test]
async fn a_sum_that_is_not_finite_is_rejected_and_changes_nothing() {
    let memory = service(Fixed(Some(1e308))).await;
    memory.add(&any_id()).await.unwrap();

    let refused = memory.add(&any_id()).await;

    assert_eq!(
        refused,
        Err(MemoryError::Rejected(DomainError::NonFiniteResult))
    );
    assert_eq!(memory.recall().await.unwrap(), Register::Holding(1e308));
}

#[tokio::test]
async fn preparing_again_keeps_the_register() {
    let db = prepared().await;
    let memory = MemoryService::new(db.clone(), Arc::new(Fixed(Some(3.0))));
    memory.add(&any_id()).await.unwrap();

    prepare(&db).await.unwrap();

    assert_eq!(memory.recall().await.unwrap(), Register::Holding(3.0));
}
