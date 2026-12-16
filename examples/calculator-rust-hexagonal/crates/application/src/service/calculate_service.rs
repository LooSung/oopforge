use std::sync::Arc;

use domain::{Calculation, CalculationId};

use super::{CalculateCommand, CalculateError, CalculationResult};
use crate::required::{CalculationRepository, DomainEventDispatcher};

pub struct CalculateService {
    repository: Arc<dyn CalculationRepository>,
    dispatcher: Arc<dyn DomainEventDispatcher>,
}

impl CalculateService {
    pub fn new(
        repository: Arc<dyn CalculationRepository>,
        dispatcher: Arc<dyn DomainEventDispatcher>,
    ) -> Self {
        Self {
            repository,
            dispatcher,
        }
    }

    pub fn handle(&self, command: CalculateCommand) -> Result<CalculationResult, CalculateError> {
        let CalculateCommand {
            operand_a,
            operator,
            operand_b,
        } = command;
        let id = CalculationId::generate();
        let mut calculation = Calculation::perform(id, operand_a, operator, operand_b)?;
        let result = CalculationResult::from(&calculation);
        let outbox = self.dispatcher.dispatch(calculation.take_events())?;
        self.repository.save(calculation, outbox)?;
        Ok(result)
    }
}
