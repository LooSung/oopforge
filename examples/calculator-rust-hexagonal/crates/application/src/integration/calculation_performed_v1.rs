use std::time::SystemTime;

/// The version is part of the type: `new` takes none, so no other version can be built.
#[derive(Debug, Clone, PartialEq)]
pub struct CalculationPerformedV1 {
    calculation_id: String,
    result: f64,
    occurred_at: SystemTime,
}

impl CalculationPerformedV1 {
    pub const SCHEMA_VERSION: u32 = 1;
    pub const EVENT_TYPE: &'static str = "CalculationPerformedV1";

    pub fn new(calculation_id: String, result: f64, occurred_at: SystemTime) -> Self {
        Self {
            calculation_id,
            result,
            occurred_at,
        }
    }

    pub fn schema_version(&self) -> u32 {
        Self::SCHEMA_VERSION
    }

    pub fn calculation_id(&self) -> &str {
        &self.calculation_id
    }

    pub fn result(&self) -> f64 {
        self.result
    }

    pub fn occurred_at(&self) -> SystemTime {
        self.occurred_at
    }
}
