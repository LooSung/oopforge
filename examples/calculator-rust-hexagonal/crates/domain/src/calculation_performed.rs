use std::time::SystemTime;

use uuid::Uuid;

use crate::CalculationId;

#[derive(Debug, Clone, PartialEq)]
pub struct CalculationPerformed {
    event_id: Uuid,
    occurred_at: SystemTime,
    calculation_id: CalculationId,
    result: f64,
}

impl CalculationPerformed {
    pub(crate) fn new(calculation_id: CalculationId, result: f64) -> Self {
        Self {
            event_id: Uuid::now_v7(),
            occurred_at: SystemTime::now(),
            calculation_id,
            result,
        }
    }

    pub fn event_id(&self) -> Uuid {
        self.event_id
    }

    pub fn occurred_at(&self) -> SystemTime {
        self.occurred_at
    }

    pub fn calculation_id(&self) -> CalculationId {
        self.calculation_id
    }

    pub fn result(&self) -> f64 {
        self.result
    }
}
