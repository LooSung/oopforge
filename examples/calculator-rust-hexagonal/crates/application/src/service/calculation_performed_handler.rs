use std::sync::Arc;

use domain::CalculationPerformed;

use super::DomainEventHandler;
use crate::integration::CalculationPerformedV1;
use crate::required::{OutboxMessage, OutboxPort, PortError};

pub struct CalculationPerformedHandler {
    outbox: Arc<dyn OutboxPort>,
}

impl CalculationPerformedHandler {
    pub fn new(outbox: Arc<dyn OutboxPort>) -> Self {
        Self { outbox }
    }
}

impl DomainEventHandler<CalculationPerformed> for CalculationPerformedHandler {
    fn handle(&self, event: &CalculationPerformed) -> Result<(), PortError> {
        let payload = CalculationPerformedV1::new(
            event.calculation_id().to_string(),
            event.result(),
            event.occurred_at(),
        );
        self.outbox
            .append(OutboxMessage::new(event.event_id(), payload))
    }
}
