use domain::Calculation;

use crate::PortError;

/// Outbound port of the write side: persists the Aggregate.
pub trait CalculationRepository: Send + Sync {
    fn save(&self, calculation: Calculation) -> Result<(), PortError>;
}
