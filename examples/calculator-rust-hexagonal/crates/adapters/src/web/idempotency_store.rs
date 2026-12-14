use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use super::api_error::ApiError;
use super::calculation_response::CalculationResponse;
use super::idempotency_key::IdempotencyKey;
use super::normalized_request::NormalizedRequest;

type Outcome = Result<CalculationResponse, ApiError>;
type Slot = Arc<Mutex<Option<StoredResult>>>;

/// Same-key requests take turns on a per-key lock, as Kotlin's `synchronized` block does.
/// A blocking lock is enough because the use case is synchronous and in memory.
#[derive(Default)]
pub(crate) struct IdempotencyStore {
    slots: Mutex<HashMap<IdempotencyKey, Slot>>,
}

/// Only a success is stored, so a failed first attempt can be retried with the same key.
struct StoredResult {
    request: NormalizedRequest,
    response: CalculationResponse,
}

impl IdempotencyStore {
    pub(crate) fn execute(
        &self,
        key: Option<IdempotencyKey>,
        request: NormalizedRequest,
        operation: impl FnOnce() -> Outcome,
    ) -> Outcome {
        let Some(key) = key else {
            return operation();
        };
        let slot = self.slot(key);
        let mut stored = slot.lock().unwrap_or_else(PoisonError::into_inner);
        replay_or_run(&mut stored, request, operation)
    }

    fn slot(&self, key: IdempotencyKey) -> Slot {
        let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(slots.entry(key).or_default())
    }
}

fn replay_or_run(
    stored: &mut Option<StoredResult>,
    request: NormalizedRequest,
    operation: impl FnOnce() -> Outcome,
) -> Outcome {
    match stored {
        Some(first) if first.request == request => Ok(first.response.clone()),
        Some(_) => Err(ApiError::IdempotencyConflict),
        None => {
            let response = operation()?;
            let first = stored.insert(StoredResult { request, response });
            Ok(first.response.clone())
        }
    }
}
