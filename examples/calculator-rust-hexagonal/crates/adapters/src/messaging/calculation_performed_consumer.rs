use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use application::integration::CalculationPerformedV1;
use application::required::{OutboxMessage, PortError};
use uuid::Uuid;

use super::OutboxConsumer;

#[derive(Debug, Default)]
pub struct CalculationPerformedConsumer {
    consumed: Mutex<Consumed>,
}

#[derive(Debug, Default)]
struct Consumed {
    message_ids: HashSet<Uuid>,
    effects: Vec<CalculationPerformedV1>,
}

impl CalculationPerformedConsumer {
    pub fn effects(&self) -> Vec<CalculationPerformedV1> {
        self.lock().effects.clone()
    }

    fn lock(&self) -> MutexGuard<'_, Consumed> {
        self.consumed.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl OutboxConsumer for CalculationPerformedConsumer {
    fn consume(&self, message: &OutboxMessage) -> Result<(), PortError> {
        let mut consumed = self.lock();
        if consumed.message_ids.insert(message.id()) {
            consumed.effects.push(message.payload().clone());
        }
        Ok(())
    }
}
