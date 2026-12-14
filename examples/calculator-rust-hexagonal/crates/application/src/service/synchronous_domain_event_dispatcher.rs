use std::sync::Arc;

use domain::{CalculationPerformed, DomainEvent};

use super::DomainEventHandler;
use crate::required::{DomainEventDispatcher, PortError};

pub struct SynchronousDomainEventDispatcher {
    calculation_performed: Vec<Arc<dyn DomainEventHandler<CalculationPerformed>>>,
}

impl SynchronousDomainEventDispatcher {
    pub fn new(
        calculation_performed: Vec<Arc<dyn DomainEventHandler<CalculationPerformed>>>,
    ) -> Self {
        Self {
            calculation_performed,
        }
    }
}

impl DomainEventDispatcher for SynchronousDomainEventDispatcher {
    fn dispatch(&self, events: Vec<DomainEvent>) -> Result<(), PortError> {
        events.iter().try_for_each(|event| match event {
            DomainEvent::CalculationPerformed(performed) => {
                notify(&self.calculation_performed, performed)
            }
        })
    }
}

fn notify<E>(handlers: &[Arc<dyn DomainEventHandler<E>>], event: &E) -> Result<(), PortError> {
    handlers
        .iter()
        .try_for_each(|handler| handler.handle(event))
}
