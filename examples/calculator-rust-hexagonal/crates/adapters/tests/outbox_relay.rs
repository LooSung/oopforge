use std::slice;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use adapters::messaging::{OutboxConsumer, OutboxRelay};
use adapters::persistence::InMemoryTransactionalAdapter;
use application::integration::CalculationPerformedV1;
use application::required::{OutboxMessage, OutboxPort, PortError, TransactionRunner};
use uuid::Uuid;

#[test]
fn leaves_message_unpublished_when_consumer_fails() {
    let store = Arc::new(InMemoryTransactionalAdapter::default());
    let message = message();
    store
        .run(Box::new(|| store.append(message.clone())))
        .unwrap();
    let relay = OutboxRelay::new(store.clone(), Arc::new(FailingConsumer));

    assert!(relay.relay().is_err());

    assert_eq!(store.unpublished().unwrap(), slice::from_ref(&message));
    assert_eq!(store.published_at(message.id()).unwrap(), None);
}

fn message() -> OutboxMessage {
    let occurred_at = SystemTime::UNIX_EPOCH + Duration::from_secs(1_787_184_000);
    let payload = CalculationPerformedV1::new(Uuid::now_v7().to_string(), 4.0, occurred_at);
    OutboxMessage::new(Uuid::now_v7(), payload)
}

struct FailingConsumer;

impl OutboxConsumer for FailingConsumer {
    fn consume(&self, _: &OutboxMessage) -> Result<(), PortError> {
        Err(PortError::new("consumer failed"))
    }
}
