use std::num::NonZeroUsize;
use std::sync::Arc;

use application::PortError;
use application::query::{HistoryQueryRepository, HistorySummary};
use domain::CalculationId;

use super::CalculationStore;

/// Read adapter: serves projections from the store.
pub struct InMemoryHistoryQueryRepository {
    store: Arc<CalculationStore>,
}

impl InMemoryHistoryQueryRepository {
    pub fn new(store: Arc<CalculationStore>) -> Self {
        Self { store }
    }
}

impl HistoryQueryRepository for InMemoryHistoryQueryRepository {
    fn list_recent(&self, limit: NonZeroUsize) -> Result<Vec<HistorySummary>, PortError> {
        Ok(self.store.read_history(|history| {
            let newest_first = history.iter().rev();
            newest_first.take(limit.get()).cloned().collect()
        }))
    }

    fn find_by_id(&self, id: CalculationId) -> Result<Option<HistorySummary>, PortError> {
        let target = id.to_string();
        Ok(self.store.read_history(|history| {
            let mut newest_first = history.iter().rev();
            newest_first
                .find(|summary| summary.calculation_id == target)
                .cloned()
        }))
    }
}
