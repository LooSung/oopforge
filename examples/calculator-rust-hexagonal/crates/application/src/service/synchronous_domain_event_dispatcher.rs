use std::sync::Arc;

use domain::{CalculationPerformed, DomainEvent};

use super::DomainEventHandler;
use crate::required::{DomainEventDispatcher, OutboxMessage, PortError};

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
    fn dispatch(&self, events: Vec<DomainEvent>) -> Result<Vec<OutboxMessage>, PortError> {
        let mut messages = Vec::new();
        for event in &events {
            match event {
                DomainEvent::CalculationPerformed(performed) => {
                    messages.extend(notify(&self.calculation_performed, performed)?);
                }
            }
        }
        Ok(messages)
    }
}

fn notify<E>(
    handlers: &[Arc<dyn DomainEventHandler<E>>],
    event: &E,
) -> Result<Vec<OutboxMessage>, PortError> {
    let mut messages = Vec::new();
    for handler in handlers {
        messages.extend(handler.handle(event)?);
    }
    Ok(messages)
}
