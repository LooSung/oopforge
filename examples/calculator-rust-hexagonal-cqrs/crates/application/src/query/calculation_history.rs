use std::num::NonZeroUsize;

use domain::CalculationId;

use super::HistorySummary;
use crate::PortError;

/// Inbound port of the read side: projections only, and no state change.
pub trait CalculationHistory: Send + Sync {
    /// Most recent first.
    fn list_recent(&self, limit: NonZeroUsize) -> Result<Vec<HistorySummary>, PortError>;

    fn find_by_id(&self, id: CalculationId) -> Result<Option<HistorySummary>, PortError>;
}
