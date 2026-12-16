use domain::CalculationPerformed;

use super::DomainEventHandler;
use crate::integration::CalculationPerformedV1;
use crate::required::{OutboxMessage, PortError};

pub struct CalculationPerformedHandler;

impl DomainEventHandler<CalculationPerformed> for CalculationPerformedHandler {
    fn handle(&self, event: &CalculationPerformed) -> Result<Vec<OutboxMessage>, PortError> {
        let payload = CalculationPerformedV1::new(
            event.calculation_id().to_string(),
            event.result(),
            event.occurred_at(),
        );
        Ok(vec![OutboxMessage::new(event.event_id(), payload)])
    }
}
