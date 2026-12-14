use crate::domain::{Calculation, CalculationId};

pub trait CalculationRepository: Send + Sync {
    fn save(&self, calculation: Calculation);

    fn find_by_id(&self, id: CalculationId) -> Option<Calculation>;
}
