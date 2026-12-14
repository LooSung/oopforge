use std::num::NonZeroUsize;

use domain::CalculationId;

use super::HistorySummary;
use crate::PortError;

/// Outbound port of the read side: answers read models, never Aggregates.
pub trait HistoryQueryRepository: Send + Sync {
    /// Most recent first.
    fn list_recent(&self, limit: NonZeroUsize) -> Result<Vec<HistorySummary>, PortError>;

    fn find_by_id(&self, id: CalculationId) -> Result<Option<HistorySummary>, PortError>;
}
