use domain::{Calculation, CalculationId};

use super::PortError;

pub trait CalculationRepository: Send + Sync {
    fn save(&self, calculation: Calculation) -> Result<(), PortError>;

    fn find_by_id(&self, id: CalculationId) -> Result<Option<Calculation>, PortError>;
}
