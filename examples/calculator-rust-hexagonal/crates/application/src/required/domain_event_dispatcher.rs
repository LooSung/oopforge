use domain::DomainEvent;

use super::{OutboxMessage, PortError};

pub trait DomainEventDispatcher: Send + Sync {
    fn dispatch(&self, events: Vec<DomainEvent>) -> Result<Vec<OutboxMessage>, PortError>;
}
