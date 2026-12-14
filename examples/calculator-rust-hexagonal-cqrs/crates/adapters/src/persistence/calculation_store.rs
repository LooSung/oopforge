use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use application::query::HistorySummary;
use domain::{Calculation, CalculationId};

/// The one store behind both sides: the write model and the history projected from it, so a
/// command is visible to the next query.
#[derive(Default)]
pub struct CalculationStore {
    calculations: Mutex<HashMap<CalculationId, Calculation>>,
    history: Mutex<Vec<HistorySummary>>,
}

impl CalculationStore {
    pub(crate) fn put_calculation(&self, calculation: Calculation) {
        lock(&self.calculations).insert(calculation.id(), calculation);
    }

    pub(crate) fn append_history(&self, summary: HistorySummary) {
        lock(&self.history).push(summary);
    }

    /// Oldest first. Only what `select` returns is copied out from under the lock.
    pub(crate) fn read_history<T>(&self, select: impl FnOnce(&[HistorySummary]) -> T) -> T {
        select(&lock(&self.history))
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
