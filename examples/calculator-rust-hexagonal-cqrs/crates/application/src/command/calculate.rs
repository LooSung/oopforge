use domain::{CalculationId, DomainError, Operator};

use crate::PortError;

/// Inbound port of the write side. It answers the new ID and nothing to read.
pub trait Calculate: Send + Sync {
    fn handle(&self, command: CalculateCommand) -> Result<CalculationId, CalculateError>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalculateCommand {
    pub operand_a: f64,
    pub operator: Operator,
    pub operand_b: f64,
}

#[derive(Debug, thiserror::Error)]
pub enum CalculateError {
    #[error("the calculation was rejected")]
    Rejected(#[from] DomainError),
    #[error("the calculation could not be completed")]
    Failed(#[from] PortError),
}
