use std::sync::Arc;

use domain::{Calculation, CalculationId};

use super::{Calculate, CalculateCommand, CalculateError, CalculationRepository};

pub struct CalculateCommandService {
    repository: Arc<dyn CalculationRepository>,
}

impl CalculateCommandService {
    pub fn new(repository: Arc<dyn CalculationRepository>) -> Self {
        Self { repository }
    }
}

impl Calculate for CalculateCommandService {
    fn handle(&self, command: CalculateCommand) -> Result<CalculationId, CalculateError> {
        let CalculateCommand {
            operand_a,
            operator,
            operand_b,
        } = command;
        let id = CalculationId::generate();
        let calculation = Calculation::perform(id, operand_a, operator, operand_b)?;
        self.repository.save(calculation)?;
        Ok(id)
    }
}
