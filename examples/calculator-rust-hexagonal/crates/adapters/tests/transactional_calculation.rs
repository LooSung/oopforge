#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::panic::{self, AssertUnwindSafe};
use std::slice;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use adapters::persistence::InMemoryTransactionalAdapter;
use application::integration::CalculationPerformedV1;
use application::required::{CalculationRepository, OutboxMessage, OutboxPort, PortError};
use application::service::{
    CalculateCommand, CalculateError, CalculateService, CalculationPerformedHandler,
    DomainEventHandler, SynchronousDomainEventDispatcher,
};
use domain::{Calculation, CalculationId, CalculationPerformed, Operator};
use uuid::Uuid;

type Handler = Arc<dyn DomainEventHandler<CalculationPerformed>>;

#[test]
fn appends_the_drained_event_to_the_outbox() {
    let store = Arc::new(InMemoryTransactionalAdapter::default());
    let service = service_with_outbox(&store);

    let result = service.handle(command(Operator::Multiply)).unwrap();

    let mut saved = store.find_by_id(result.calculation_id).unwrap().unwrap();
    assert!(saved.take_events().is_empty());
    assert_eq!(store.unpublished().unwrap().len(), 1);
}

#[test]
fn stores_neither_calculation_nor_outbox_when_a_handler_fails() {
    let store = Arc::new(InMemoryTransactionalAdapter::default());
    let failing = Arc::new(FailingHandler::default());
    let service = service(
        &store,
        vec![Arc::new(CalculationPerformedHandler), failing.clone()],
    );

    let error = service.handle(command(Operator::Divide)).unwrap_err();

    assert!(matches!(error, CalculateError::Failed(_)));
    let calculation_id = failing.event().calculation_id();
    assert!(store.find_by_id(calculation_id).unwrap().is_none());
    assert!(store.unpublished().unwrap().is_empty());
}

#[test]
fn a_panicking_handler_leaves_nothing_behind() {
    let store = Arc::new(InMemoryTransactionalAdapter::default());
    let service = service(
        &store,
        vec![
            Arc::new(CalculationPerformedHandler),
            Arc::new(PanickingHandler),
        ],
    );

    let panicked = panic::catch_unwind(AssertUnwindSafe(|| service.handle(command(Operator::Add))));

    assert!(panicked.is_err());
    assert!(store.unpublished().unwrap().is_empty());
    let next = service_with_outbox(&store).handle(command(Operator::Add));
    assert!(next.is_ok());
}

#[test]
fn saves_a_calculation_and_its_outbox_rows_together() {
    let store = InMemoryTransactionalAdapter::default();
    let calculation = calculation();
    let id = calculation.id();
    let message = message(id);

    store.save(calculation, vec![message.clone()]).unwrap();

    assert!(store.find_by_id(id).unwrap().is_some());
    assert_eq!(store.unpublished().unwrap(), slice::from_ref(&message));
}

fn service(store: &Arc<InMemoryTransactionalAdapter>, handlers: Vec<Handler>) -> CalculateService {
    let dispatcher = Arc::new(SynchronousDomainEventDispatcher::new(handlers));
    CalculateService::new(store.clone(), dispatcher)
}

fn service_with_outbox(store: &Arc<InMemoryTransactionalAdapter>) -> CalculateService {
    service(store, vec![Arc::new(CalculationPerformedHandler)])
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

fn message(id: CalculationId) -> OutboxMessage {
    let payload = CalculationPerformedV1::new(id.to_string(), 5.0, SystemTime::now());
    OutboxMessage::new(Uuid::now_v7(), payload)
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
    fn handle(&self, event: &CalculationPerformed) -> Result<Vec<OutboxMessage>, PortError> {
        *self.event.lock().unwrap() = Some(event.clone());
        Err(PortError::new("handler failed"))
    }
}

struct PanickingHandler;

impl DomainEventHandler<CalculationPerformed> for PanickingHandler {
    fn handle(&self, _: &CalculationPerformed) -> Result<Vec<OutboxMessage>, PortError> {
        panic!("handler failed after another handler mapped the event")
    }
}
