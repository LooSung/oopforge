use std::sync::Arc;
use std::time::SystemTime;

use application::required::{OutboxPort, PortError};

use super::OutboxConsumer;

pub struct OutboxRelay {
    outbox: Arc<dyn OutboxPort>,
    consumer: Arc<dyn OutboxConsumer>,
}

impl OutboxRelay {
    pub fn new(outbox: Arc<dyn OutboxPort>, consumer: Arc<dyn OutboxConsumer>) -> Self {
        Self { outbox, consumer }
    }

    /// Marks a message published only after the consumer took it: delivery is at least once,
    /// so consumers deduplicate by message ID.
    pub fn relay(&self) -> Result<(), PortError> {
        for message in self.outbox.unpublished()? {
            self.consumer.consume(&message)?;
            self.outbox
                .mark_published(message.id(), SystemTime::now())?;
        }
        Ok(())
    }
}
