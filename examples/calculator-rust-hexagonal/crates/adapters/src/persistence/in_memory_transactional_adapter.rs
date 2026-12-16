use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use application::required::{CalculationRepository, OutboxMessage, OutboxPort, PortError};
use domain::{Calculation, CalculationId};
use uuid::Uuid;

/// One store behind both ports: `save` writes a calculation and its outbox rows under one
/// lock, so they commit together. A database adapter opens and commits its transaction
/// inside `save` the same way; no transaction outlives the call.
#[derive(Debug, Default)]
pub struct InMemoryTransactionalAdapter {
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    calculations: HashMap<CalculationId, Calculation>,
    outbox: Vec<OutboxRow>,
}

#[derive(Debug)]
struct OutboxRow {
    message: OutboxMessage,
    published_at: Option<SystemTime>,
}

impl State {
    fn row(&mut self, message_id: Uuid) -> Option<&mut OutboxRow> {
        self.outbox
            .iter_mut()
            .find(|row| row.message.id() == message_id)
    }
}

impl InMemoryTransactionalAdapter {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl CalculationRepository for InMemoryTransactionalAdapter {
    fn save(&self, calculation: Calculation, outbox: Vec<OutboxMessage>) -> Result<(), PortError> {
        let mut state = self.lock();
        state.calculations.insert(calculation.id(), calculation);
        let rows = outbox.into_iter().map(|message| OutboxRow {
            message,
            published_at: None,
        });
        state.outbox.extend(rows);
        Ok(())
    }

    fn find_by_id(&self, id: CalculationId) -> Result<Option<Calculation>, PortError> {
        Ok(self.lock().calculations.get(&id).cloned())
    }
}

impl OutboxPort for InMemoryTransactionalAdapter {
    fn unpublished(&self) -> Result<Vec<OutboxMessage>, PortError> {
        let state = self.lock();
        let rows = state.outbox.iter().filter(|row| row.published_at.is_none());
        Ok(rows.map(|row| row.message.clone()).collect())
    }

    fn mark_published(&self, message_id: Uuid, published_at: SystemTime) -> Result<(), PortError> {
        let mut state = self.lock();
        let row = state.row(message_id);
        let row = row.ok_or_else(|| PortError::new("unknown outbox message"))?;
        row.published_at = Some(published_at);
        Ok(())
    }

    fn published_at(&self, message_id: Uuid) -> Result<Option<SystemTime>, PortError> {
        Ok(self.lock().row(message_id).and_then(|row| row.published_at))
    }
}
