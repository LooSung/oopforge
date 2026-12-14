use uuid::Uuid;

use crate::integration::CalculationPerformedV1;

/// The aggregate ID and event type are read from the payload, so they cannot disagree with it.
#[derive(Debug, Clone, PartialEq)]
pub struct OutboxMessage {
    id: Uuid,
    payload: CalculationPerformedV1,
}

impl OutboxMessage {
    pub fn new(id: Uuid, payload: CalculationPerformedV1) -> Self {
        Self { id, payload }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn aggregate_id(&self) -> &str {
        self.payload.calculation_id()
    }

    pub fn event_type(&self) -> &'static str {
        CalculationPerformedV1::EVENT_TYPE
    }

    pub fn payload(&self) -> &CalculationPerformedV1 {
        &self.payload
    }
}
