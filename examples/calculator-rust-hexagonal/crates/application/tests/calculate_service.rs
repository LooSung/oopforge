#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use application::provided::{Calculate, CalculateCommand};
use application::required::{
    CalculationRepository, DomainEventDispatcher, PortError, TransactionRunner, TransactionWork,
};
use application::service::CalculateService;
use domain::{Calculation, CalculationId, DomainEvent, Operator};

type Calls = Arc<Mutex<Vec<&'static str>>>;

#[test]
fn saves_then_dispatches_the_events_once() {
    let calls = Calls::default();
    let repository = Arc::new(RecordingRepository::new(&calls));
    let dispatcher = Arc::new(RecordingDispatcher::new(&calls));
    let transactions = Arc::new(RecordingTransactionRunner(Arc::clone(&calls)));
    let service = CalculateService::new(repository.clone(), transactions, dispatcher.clone());

    service.handle(command(2.0, Operator::Add, 3.0)).unwrap();

    assert_eq!(*calls.lock().unwrap(), ["transaction", "save", "dispatch"]);
    assert_eq!(dispatcher.invocations(), 1);
    assert_eq!(dispatcher.events().len(), 1);
    assert!(repository.saved().take_events().is_empty());
}

fn command(operand_a: f64, operator: Operator, operand_b: f64) -> CalculateCommand {
    CalculateCommand {
        operand_a,
        operator,
        operand_b,
    }
}

struct RecordingTransactionRunner(Calls);

impl TransactionRunner for RecordingTransactionRunner {
    fn run(&self, work: TransactionWork<'_>) -> Result<(), PortError> {
        self.0.lock().unwrap().push("transaction");
        work()
    }
}

struct RecordingRepository {
    calls: Calls,
    saved: Mutex<Option<Calculation>>,
}

impl RecordingRepository {
    fn new(calls: &Calls) -> Self {
        let calls = Arc::clone(calls);
        Self {
            calls,
            saved: Mutex::default(),
        }
    }

    fn saved(&self) -> Calculation {
        self.saved
            .lock()
            .unwrap()
            .clone()
            .expect("a saved calculation")
    }
}

impl CalculationRepository for RecordingRepository {
    fn save(&self, calculation: Calculation) -> Result<(), PortError> {
        self.calls.lock().unwrap().push("save");
        *self.saved.lock().unwrap() = Some(calculation);
        Ok(())
    }

    fn find_by_id(&self, id: CalculationId) -> Result<Option<Calculation>, PortError> {
        let saved = self.saved.lock().unwrap().clone();
        Ok(saved.filter(|calculation| calculation.id() == id))
    }
}

struct RecordingDispatcher {
    calls: Calls,
    dispatched: Mutex<Vec<Vec<DomainEvent>>>,
}

impl RecordingDispatcher {
    fn new(calls: &Calls) -> Self {
        let calls = Arc::clone(calls);
        Self {
            calls,
            dispatched: Mutex::default(),
        }
    }

    fn invocations(&self) -> usize {
        self.dispatched.lock().unwrap().len()
    }

    fn events(&self) -> Vec<DomainEvent> {
        self.dispatched.lock().unwrap().concat()
    }
}

impl DomainEventDispatcher for RecordingDispatcher {
    fn dispatch(&self, events: Vec<DomainEvent>) -> Result<(), PortError> {
        self.calls.lock().unwrap().push("dispatch");
        self.dispatched.lock().unwrap().push(events);
        Ok(())
    }
}
