use domain::{Calculation, CalculationId, DomainError, Operator};

use crate::required::PortError;

pub trait Calculate: Send + Sync {
    fn handle(&self, command: CalculateCommand) -> Result<CalculationResult, CalculateError>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalculateCommand {
    pub operand_a: f64,
    pub operator: Operator,
    pub operand_b: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalculationResult {
    pub calculation_id: CalculationId,
    pub operand_a: f64,
    pub operator: Operator,
    pub operand_b: f64,
    pub result: f64,
}

impl From<&Calculation> for CalculationResult {
    fn from(calculation: &Calculation) -> Self {
        Self {
            calculation_id: calculation.id(),
            operand_a: calculation.operand_a(),
            operator: calculation.operator(),
            operand_b: calculation.operand_b(),
            result: calculation.result(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CalculateError {
    #[error("the calculation was rejected")]
    Rejected(#[from] DomainError),
    #[error("the calculation could not be completed")]
    Failed(#[from] PortError),
}
