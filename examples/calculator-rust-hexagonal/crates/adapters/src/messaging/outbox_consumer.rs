use application::required::{OutboxMessage, PortError};

pub trait OutboxConsumer: Send + Sync {
    fn consume(&self, message: &OutboxMessage) -> Result<(), PortError>;
}
