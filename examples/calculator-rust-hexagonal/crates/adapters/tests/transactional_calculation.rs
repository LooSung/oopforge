#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Mutex};

use adapters::persistence::InMemoryTransactionalAdapter;
use application::provided::{Calculate, CalculateCommand, CalculateError};
use application::required::{CalculationRepository, OutboxPort, PortError, TransactionRunner};
use application::service::{
    CalculateService, CalculationPerformedHandler, DomainEventHandler,
    SynchronousDomainEventDispatcher,
};
use domain::{Calculation, CalculationId, CalculationPerformed, Operator};

type Handler = Arc<dyn DomainEventHandler<CalculationPerformed>>;

#[test]
fn appends_the_drained_event_to_the_outbox() {
    let store = Arc::new(InMemoryTransactionalAdapter::default());
    let outbox: Handler = Arc::new(CalculationPerformedHandler::new(store.clone()));
    let service = service(&store, vec![outbox]);

    let result = service.handle(command(Operator::Multiply)).unwrap();

    let mut saved = store.find_by_id(result.calculation_id).unwrap().unwrap();
    assert!(saved.take_events().is_empty());
    assert_eq!(store.unpublished().unwrap().len(), 1);
}

#[test]
fn rolls_back_calculation_and_outbox_when_a_handler_fails() {
    let store = Arc::new(InMemoryTransactionalAdapter::default());
    let failing = Arc::new(FailingHandler::default());
    let outbox: Handler = Arc::new(CalculationPerformedHandler::new(store.clone()));
    let service = service(&store, vec![outbox, failing.clone()]);

    let error = service.handle(command(Operator::Divide)).unwrap_err();

    assert!(matches!(error, CalculateError::Failed(_)));
    let calculation_id = failing.event().calculation_id();
    assert!(store.find_by_id(calculation_id).unwrap().is_none());
    assert!(store.unpublished().unwrap().is_empty());
}

#[test]
fn a_panic_inside_a_transaction_leaves_nothing_behind() {
    let store = InMemoryTransactionalAdapter::default();
    let calculation = calculation();
    let id = calculation.id();

    let panicked = panic::catch_unwind(AssertUnwindSafe(|| {
        store.run(Box::new(|| {
            store.save(calculation)?;
            panic!("work failed after a write")
        }))
    }));

    assert!(panicked.is_err());
    assert!(store.find_by_id(id).unwrap().is_none());
    assert!(store.run(Box::new(|| Ok(()))).is_ok());
}

#[test]
fn rejects_a_nested_transaction_and_a_write_outside_one() {
    let store = InMemoryTransactionalAdapter::default();

    let nested = store.run(Box::new(|| store.run(Box::new(|| Ok(())))));

    assert!(nested.is_err());
    assert!(store.save(calculation()).is_err());
}

fn service(store: &Arc<InMemoryTransactionalAdapter>, handlers: Vec<Handler>) -> CalculateService {
    let dispatcher = Arc::new(SynchronousDomainEventDispatcher::new(handlers));
    CalculateService::new(store.clone(), store.clone(), dispatcher)
}

fn command(operator: Operator) -> CalculateCommand {
    CalculateCommand {
        operand_a: 8.0,
        operator,
        operand_b: 4.0,
    }
}

fn calculation() -> Calculation {
    Calculation::perform(CalculationId::generate(), 2.0, Operator::Add, 3.0).unwrap()
}

#[derive(Default)]
struct FailingHandler {
    event: Mutex<Option<CalculationPerformed>>,
}

impl FailingHandler {
    fn event(&self) -> CalculationPerformed {
        self.event
            .lock()
            .unwrap()
            .clone()
            .expect("the handler saw the event")
    }
}

impl DomainEventHandler<CalculationPerformed> for FailingHandler {
    fn handle(&self, event: &CalculationPerformed) -> Result<(), PortError> {
        *self.event.lock().unwrap() = Some(event.clone());
        Err(PortError::new("handler failed"))
    }
}
