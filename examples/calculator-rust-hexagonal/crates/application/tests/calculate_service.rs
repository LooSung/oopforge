#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use application::integration::CalculationPerformedV1;
use application::required::{
    CalculationRepository, DomainEventDispatcher, OutboxMessage, PortError,
};
use application::service::{CalculateCommand, CalculateService};
use domain::{Calculation, CalculationId, DomainEvent, Operator};
use uuid::Uuid;

type Calls = Arc<Mutex<Vec<&'static str>>>;

#[test]
fn dispatches_the_events_once_then_saves_the_calculation_with_their_messages() {
    let calls = Calls::default();
    let repository = Arc::new(RecordingRepository::new(&calls));
    let dispatcher = Arc::new(RecordingDispatcher::new(&calls));
    let service = CalculateService::new(repository.clone(), dispatcher.clone());

    service.handle(command(2.0, Operator::Add, 3.0)).unwrap();

    assert_eq!(*calls.lock().unwrap(), ["dispatch", "save"]);
    assert_eq!(dispatcher.invocations(), 1);
    assert_eq!(dispatcher.events().len(), 1);
    let (mut saved, outbox) = repository.saved();
    assert!(saved.take_events().is_empty());
    assert_eq!(outbox, [dispatcher.message()]);
}

fn command(operand_a: f64, operator: Operator, operand_b: f64) -> CalculateCommand {
    CalculateCommand {
        operand_a,
        operator,
        operand_b,
    }
}

type Saved = (Calculation, Vec<OutboxMessage>);

struct RecordingRepository {
    calls: Calls,
    saved: Mutex<Option<Saved>>,
}

impl RecordingRepository {
    fn new(calls: &Calls) -> Self {
        let calls = Arc::clone(calls);
        Self {
            calls,
            saved: Mutex::default(),
        }
    }

    fn saved(&self) -> Saved {
        self.saved
            .lock()
            .unwrap()
            .clone()
            .expect("a saved calculation")
    }
}

impl CalculationRepository for RecordingRepository {
    fn save(&self, calculation: Calculation, outbox: Vec<OutboxMessage>) -> Result<(), PortError> {
        self.calls.lock().unwrap().push("save");
        *self.saved.lock().unwrap() = Some((calculation, outbox));
        Ok(())
    }

    fn find_by_id(&self, id: CalculationId) -> Result<Option<Calculation>, PortError> {
        let saved = self.saved.lock().unwrap().clone();
        Ok(saved
            .map(|(calculation, _)| calculation)
            .filter(|calculation| calculation.id() == id))
    }
}

struct RecordingDispatcher {
    calls: Calls,
    dispatched: Mutex<Vec<Vec<DomainEvent>>>,
    message: OutboxMessage,
}

impl RecordingDispatcher {
    fn new(calls: &Calls) -> Self {
        let calls = Arc::clone(calls);
        let payload =
            CalculationPerformedV1::new(Uuid::now_v7().to_string(), 5.0, SystemTime::now());
        Self {
            calls,
            dispatched: Mutex::default(),
            message: OutboxMessage::new(Uuid::now_v7(), payload),
        }
    }

    fn invocations(&self) -> usize {
        self.dispatched.lock().unwrap().len()
    }

    fn events(&self) -> Vec<DomainEvent> {
        self.dispatched.lock().unwrap().concat()
    }

    fn message(&self) -> OutboxMessage {
        self.message.clone()
    }
}

impl DomainEventDispatcher for RecordingDispatcher {
    fn dispatch(&self, events: Vec<DomainEvent>) -> Result<Vec<OutboxMessage>, PortError> {
        self.calls.lock().unwrap().push("dispatch");
        self.dispatched.lock().unwrap().push(events);
        Ok(vec![self.message()])
    }
}
