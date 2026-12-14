use crate::required::PortError;

pub trait DomainEventHandler<E>: Send + Sync {
    fn handle(&self, event: &E) -> Result<(), PortError>;
}
