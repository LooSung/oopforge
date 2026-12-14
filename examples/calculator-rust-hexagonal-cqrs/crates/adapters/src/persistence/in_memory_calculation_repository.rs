use std::sync::Arc;

use application::PortError;
use application::command::CalculationRepository;
use application::query::HistorySummary;
use domain::Calculation;

use super::CalculationStore;

/// Write adapter: persists the Aggregate and projects the read model.
pub struct InMemoryCalculationRepository {
    store: Arc<CalculationStore>,
}

impl InMemoryCalculationRepository {
    pub fn new(store: Arc<CalculationStore>) -> Self {
        Self { store }
    }
}

impl CalculationRepository for InMemoryCalculationRepository {
    fn save(&self, calculation: Calculation) -> Result<(), PortError> {
        let summary = HistorySummary::from(&calculation);
        self.store.put_calculation(calculation);
        self.store.append_history(summary);
        Ok(())
    }
}
