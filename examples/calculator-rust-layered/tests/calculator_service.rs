use std::sync::Arc;

use calculator::domain::Operator;
use calculator::repository::{CalculationRepository, InMemoryCalculationRepository};
use calculator::service::{CalculateCommand, CalculatorService};
use uuid::Uuid;

const SIX_TIMES_SEVEN: CalculateCommand = CalculateCommand {
    operand_a: 6.0,
    operator: Operator::Multiply,
    operand_b: 7.0,
};

#[test]
fn calculates_product() {
    let service = CalculatorService::new(Arc::new(InMemoryCalculationRepository::default()));

    let result = service.calculate(SIX_TIMES_SEVEN).unwrap();

    assert_eq!(result.result, 42.0);
    assert!(Uuid::parse_str(&result.calculation_id.to_string()).is_ok());
}

#[test]
fn stores_the_calculation_under_its_id() {
    let repository = Arc::new(InMemoryCalculationRepository::default());
    let service = CalculatorService::new(repository.clone());

    let result = service.calculate(SIX_TIMES_SEVEN).unwrap();
    let stored = repository.find_by_id(result.calculation_id).unwrap();

    assert_eq!(stored.result(), 42.0);
}
