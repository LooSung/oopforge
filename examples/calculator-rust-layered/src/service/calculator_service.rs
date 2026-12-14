use std::sync::Arc;

use crate::domain::{Calculation, CalculationId, DomainError, Operator};
use crate::repository::CalculationRepository;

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

pub struct CalculatorService {
    repository: Arc<dyn CalculationRepository>,
}

impl CalculatorService {
    pub fn new(repository: Arc<dyn CalculationRepository>) -> Self {
        Self { repository }
    }

    pub fn calculate(&self, command: CalculateCommand) -> Result<CalculationResult, DomainError> {
        let CalculateCommand {
            operand_a,
            operator,
            operand_b,
        } = command;
        let id = CalculationId::generate();
        let calculation = Calculation::perform(id, operand_a, operator, operand_b)?;
        let result = CalculationResult::from(&calculation);
        self.repository.save(calculation);
        Ok(result)
    }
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
