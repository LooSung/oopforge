use std::num::NonZeroUsize;
use std::sync::Arc;

use domain::CalculationId;

use super::{CalculationHistory, HistoryQueryRepository, HistorySummary};
use crate::PortError;

pub struct HistoryQueryService {
    repository: Arc<dyn HistoryQueryRepository>,
}

impl HistoryQueryService {
    pub fn new(repository: Arc<dyn HistoryQueryRepository>) -> Self {
        Self { repository }
    }
}

impl CalculationHistory for HistoryQueryService {
    fn list_recent(&self, limit: NonZeroUsize) -> Result<Vec<HistorySummary>, PortError> {
        self.repository.list_recent(limit)
    }

    fn find_by_id(&self, id: CalculationId) -> Result<Option<HistorySummary>, PortError> {
        self.repository.find_by_id(id)
    }
}
