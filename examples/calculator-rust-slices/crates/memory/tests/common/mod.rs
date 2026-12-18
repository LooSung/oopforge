#![allow(
    dead_code,
    clippy::unwrap_used,
    reason = "each test file uses some helpers; a failure fails the calling test"
)]

//! Stand-ins for the `CalculationResults` contract: a trait this feature keeps on purpose,
//! so faking it is the point. The memory's own SQL always runs on the real engine.

use std::sync::Arc;

use async_trait::async_trait;
use domain::CalculationId;
use memory::{CalculationResults, LookupFailed, MemoryService, prepare};
use store::Db;

/// Answers the same result for every ID; `None` means no calculation has it.
pub struct Fixed(pub Option<f64>);

pub struct Failing;

#[async_trait]
impl CalculationResults for Fixed {
    async fn result_of(&self, _: &CalculationId) -> Result<Option<f64>, LookupFailed> {
        Ok(self.0)
    }
}

#[async_trait]
impl CalculationResults for Failing {
    async fn result_of(&self, _: &CalculationId) -> Result<Option<f64>, LookupFailed> {
        Err(LookupFailed)
    }
}

pub async fn prepared() -> Db {
    let db = Db::connect("sqlite::memory:").await.unwrap();
    prepare(&db).await.unwrap();
    db
}

pub async fn service(results: impl CalculationResults + 'static) -> MemoryService {
    MemoryService::new(prepared().await, Arc::new(results))
}
