use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};
use std::time::SystemTime;

use application::required::{
    CalculationRepository, OutboxMessage, OutboxPort, PortError, TransactionRunner, TransactionWork,
};
use domain::{Calculation, CalculationId};
use uuid::Uuid;

/// One store behind three ports, so a calculation and its outbox rows commit together.
/// Open transactions are keyed by thread, as Kotlin's `ThreadLocal` is: the ports are
/// synchronous, so `work` never moves to another thread before it returns.
#[derive(Debug, Default)]
pub struct InMemoryTransactionalAdapter {
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    calculations: HashMap<CalculationId, Calculation>,
    outbox: Vec<OutboxRow>,
    open: HashMap<ThreadId, Pending>,
}

#[derive(Debug, Default)]
struct Pending {
    calculations: HashMap<CalculationId, Calculation>,
    messages: Vec<OutboxMessage>,
}

#[derive(Debug)]
struct OutboxRow {
    message: OutboxMessage,
    published_at: Option<SystemTime>,
}

/// Closes in `drop`, under one lock, on every path: committed writes are applied, and an
/// `Err` or a panic in `work` discards them, so the thread can open its next transaction.
struct OpenTransaction<'a> {
    store: &'a InMemoryTransactionalAdapter,
    thread: ThreadId,
    committed: bool,
}

impl OpenTransaction<'_> {
    fn commit(mut self) {
        self.committed = true;
    }
}

impl Drop for OpenTransaction<'_> {
    fn drop(&mut self) {
        let mut state = self.store.lock();
        let pending = state.open.remove(&self.thread);
        if let Some(pending) = pending.filter(|_| self.committed) {
            state.apply(pending);
        }
    }
}

impl State {
    fn apply(&mut self, pending: Pending) {
        self.calculations.extend(pending.calculations);
        let rows = pending.messages.into_iter().map(|message| OutboxRow {
            message,
            published_at: None,
        });
        self.outbox.extend(rows);
    }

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

    fn begin(&self) -> Result<OpenTransaction<'_>, PortError> {
        let thread = thread::current().id();
        match self.lock().open.entry(thread) {
            Entry::Occupied(_) => Err(PortError::new("nested transactions are not supported")),
            Entry::Vacant(slot) => {
                slot.insert(Pending::default());
                Ok(OpenTransaction {
                    store: self,
                    thread,
                    committed: false,
                })
            }
        }
    }

    fn write(&self, change: impl FnOnce(&mut Pending)) -> Result<(), PortError> {
        let mut state = self.lock();
        let pending = state.open.get_mut(&thread::current().id());
        let pending =
            pending.ok_or_else(|| PortError::new("operation requires an active transaction"))?;
        change(pending);
        Ok(())
    }
}

impl TransactionRunner for InMemoryTransactionalAdapter {
    fn run(&self, work: TransactionWork<'_>) -> Result<(), PortError> {
        let transaction = self.begin()?;
        work()?;
        transaction.commit();
        Ok(())
    }
}

impl CalculationRepository for InMemoryTransactionalAdapter {
    fn save(&self, calculation: Calculation) -> Result<(), PortError> {
        self.write(|pending| {
            pending.calculations.insert(calculation.id(), calculation);
        })
    }

    fn find_by_id(&self, id: CalculationId) -> Result<Option<Calculation>, PortError> {
        let state = self.lock();
        let pending = state.open.get(&thread::current().id());
        let uncommitted = pending.and_then(|pending| pending.calculations.get(&id));
        Ok(uncommitted.or_else(|| state.calculations.get(&id)).cloned())
    }
}

impl OutboxPort for InMemoryTransactionalAdapter {
    fn append(&self, message: OutboxMessage) -> Result<(), PortError> {
        self.write(|pending| pending.messages.push(message))
    }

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
