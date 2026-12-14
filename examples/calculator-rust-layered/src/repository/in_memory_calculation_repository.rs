use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::CalculationRepository;
use crate::domain::{Calculation, CalculationId};

#[derive(Debug, Default)]
pub struct InMemoryCalculationRepository {
    store: Mutex<HashMap<CalculationId, Calculation>>,
}

impl InMemoryCalculationRepository {
    fn store(&self) -> MutexGuard<'_, HashMap<CalculationId, Calculation>> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl CalculationRepository for InMemoryCalculationRepository {
    fn save(&self, calculation: Calculation) {
        self.store().insert(calculation.id(), calculation);
    }

    fn find_by_id(&self, id: CalculationId) -> Option<Calculation> {
        self.store().get(&id).cloned()
    }
}
