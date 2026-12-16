use crate::required::{OutboxMessage, PortError};

/// Returns the outbox messages the event maps to; the repository stores them with the
/// Aggregate in one commit.
pub trait DomainEventHandler<E>: Send + Sync {
    fn handle(&self, event: &E) -> Result<Vec<OutboxMessage>, PortError>;
}
