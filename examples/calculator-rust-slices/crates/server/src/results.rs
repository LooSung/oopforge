use std::sync::Arc;

use async_trait::async_trait;
use calculation::CalculationService;
use domain::CalculationId;
use memory::{CalculationResults, LookupFailed};

/// The memory feature's contract, kept by calling the calculation feature's service.
pub(crate) struct Results(Arc<CalculationService>);

impl Results {
    pub(crate) fn new(calculations: Arc<CalculationService>) -> Self {
        Self(calculations)
    }
}

/// A failed lookup stays a failure; the calculation feature has already logged its cause.
#[async_trait]
impl CalculationResults for Results {
    async fn result_of(&self, id: &CalculationId) -> Result<Option<f64>, LookupFailed> {
        let found = self.0.find(id).await.map_err(|_| LookupFailed)?;
        Ok(found.map(|calculation| calculation.result()))
    }
}
