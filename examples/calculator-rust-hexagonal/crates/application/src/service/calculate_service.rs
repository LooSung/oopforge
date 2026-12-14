use std::sync::Arc;

use domain::{Calculation, CalculationId, DomainEvent};

use crate::provided::{Calculate, CalculateCommand, CalculateError, CalculationResult};
use crate::required::{CalculationRepository, DomainEventDispatcher, PortError, TransactionRunner};

pub struct CalculateService {
    repository: Arc<dyn CalculationRepository>,
    transactions: Arc<dyn TransactionRunner>,
    dispatcher: Arc<dyn DomainEventDispatcher>,
}

impl CalculateService {
    pub fn new(
        repository: Arc<dyn CalculationRepository>,
        transactions: Arc<dyn TransactionRunner>,
        dispatcher: Arc<dyn DomainEventDispatcher>,
    ) -> Self {
        Self {
            repository,
            transactions,
            dispatcher,
        }
    }

    fn store(&self, calculation: Calculation, events: Vec<DomainEvent>) -> Result<(), PortError> {
        self.repository.save(calculation)?;
        self.dispatcher.dispatch(events)
    }
}

impl Calculate for CalculateService {
    fn handle(&self, command: CalculateCommand) -> Result<CalculationResult, CalculateError> {
        let CalculateCommand {
            operand_a,
            operator,
            operand_b,
        } = command;
        let id = CalculationId::generate();
        let mut calculation = Calculation::perform(id, operand_a, operator, operand_b)?;
        let result = CalculationResult::from(&calculation);
        let events = calculation.take_events();
        self.transactions
            .run(Box::new(|| self.store(calculation, events)))?;
        Ok(result)
    }
}
