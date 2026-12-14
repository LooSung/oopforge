use domain::DomainEvent;

use super::PortError;

pub trait DomainEventDispatcher: Send + Sync {
    fn dispatch(&self, events: Vec<DomainEvent>) -> Result<(), PortError>;
}
