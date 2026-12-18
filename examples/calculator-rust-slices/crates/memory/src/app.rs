//! Concurrency: a conditional write that rejects. `add` reads the register with its version
//! and writes only while that version is unchanged; otherwise it answers
//! `MemoryError::Changed` (409) and writes nothing. No retry: the service has no seam to put
//! a competing write between its read and its write, so a retry loop would ship untested.

mod db;

use std::sync::Arc;

use async_trait::async_trait;
use domain::{CalculationId, DomainError, Register};
use store::Db;

/// What this feature needs from the calculation feature, owned here. A failed lookup is an
/// error, never `Ok(None)`.
#[async_trait]
pub trait CalculationResults: Send + Sync {
    async fn result_of(&self, id: &CalculationId) -> Result<Option<f64>, LookupFailed>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the calculation lookup failed")]
pub struct LookupFailed;

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum MemoryError {
    #[error("no calculation has this ID")]
    CalculationNotFound,
    #[error("the memory changed between its read and its write")]
    Changed,
    #[error(transparent)]
    Rejected(#[from] DomainError),
    #[error(transparent)]
    Lookup(#[from] LookupFailed),
    #[error("a memory statement failed; app::db logged the cause")]
    Failed,
}

/// Creates this feature's table and its one row; safe to call again on a prepared database.
pub async fn prepare(db: &Db) -> Result<(), MemoryError> {
    db::create_table(db).await
}

pub struct MemoryService {
    db: Db,
    results: Arc<dyn CalculationResults>,
}

impl MemoryService {
    pub fn new(db: Db, results: Arc<dyn CalculationResults>) -> Self {
        Self { db, results }
    }

    /// M+. The lookup finishes before this feature's first statement starts.
    pub async fn add(&self, id: &CalculationId) -> Result<Register, MemoryError> {
        let found = self.results.result_of(id).await?;
        let amount = found.ok_or(MemoryError::CalculationNotFound)?;
        let stored = db::read(&self.db).await?;
        let next = stored.register.plus(amount)?;
        db::write(&self.db, next, stored.version).await?;
        Ok(next)
    }

    pub async fn recall(&self) -> Result<Register, MemoryError> {
        Ok(db::read(&self.db).await?.register)
    }
}
