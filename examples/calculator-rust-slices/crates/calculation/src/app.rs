//! Concurrency: insert-only. Each calculation is a new row under a new ID and no row is
//! ever updated, so two requests never write the same row.

mod db;

use domain::{Calculation, CalculationId, DomainError, Operator};
use store::Db;
use uuid::Uuid;

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum CalculationError {
    #[error(transparent)]
    Rejected(#[from] DomainError),
    #[error("a calculation statement failed; app::db logged the cause")]
    Failed,
}

/// Creates this feature's table; safe to call again on a prepared database.
pub async fn prepare(db: &Db) -> Result<(), CalculationError> {
    db::create_table(db).await
}

pub struct CalculationService {
    db: Db,
}

impl CalculationService {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    /// The ID is minted here, outside the domain: version 7, so IDs sort by creation time.
    pub async fn calculate(
        &self,
        operand_a: f64,
        operator: Operator,
        operand_b: f64,
    ) -> Result<Calculation, CalculationError> {
        let id = CalculationId::from(Uuid::now_v7().as_u128());
        let calculation = Calculation::perform(id, operand_a, operator, operand_b)?;
        db::insert(&self.db, &calculation).await?;
        Ok(calculation)
    }

    pub async fn find(&self, id: &CalculationId) -> Result<Option<Calculation>, CalculationError> {
        db::find(&self.db, id).await
    }
}
