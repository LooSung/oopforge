use std::slice;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use adapters::messaging::{OutboxConsumer, OutboxRelay};
use adapters::persistence::InMemoryTransactionalAdapter;
use application::integration::CalculationPerformedV1;
use application::required::{CalculationRepository, OutboxMessage, OutboxPort, PortError};
use domain::{Calculation, CalculationId, Operator};
use uuid::Uuid;

#[test]
fn leaves_message_unpublished_when_consumer_fails() {
    let store = Arc::new(InMemoryTransactionalAdapter::default());
    let calculation = Calculation::perform(CalculationId::generate(), 2.0, Operator::Add, 2.0);
    let calculation = calculation.unwrap();
    let message = message(calculation.id());
    store.save(calculation, vec![message.clone()]).unwrap();
    let relay = OutboxRelay::new(store.clone(), Arc::new(FailingConsumer));

    assert!(relay.relay().is_err());

    assert_eq!(store.unpublished().unwrap(), slice::from_ref(&message));
    assert_eq!(store.published_at(message.id()).unwrap(), None);
}

fn message(id: CalculationId) -> OutboxMessage {
    let occurred_at = SystemTime::UNIX_EPOCH + Duration::from_secs(1_787_184_000);
    let payload = CalculationPerformedV1::new(id.to_string(), 4.0, occurred_at);
    OutboxMessage::new(Uuid::now_v7(), payload)
}

struct FailingConsumer;

impl OutboxConsumer for FailingConsumer {
    fn consume(&self, _: &OutboxMessage) -> Result<(), PortError> {
        Err(PortError::new("consumer failed"))
    }
}
