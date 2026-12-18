use domain::{Calculation, CalculationId, DomainError, Operator};

const ID: u128 = 7;

fn perform(a: f64, operator: Operator, b: f64) -> Result<Calculation, DomainError> {
    Calculation::perform(CalculationId::from(ID), a, operator, b)
}

#[test]
fn performs_each_operator() {
    let cases = [
        (Operator::Add, 10.0),
        (Operator::Subtract, 6.0),
        (Operator::Multiply, 16.0),
        (Operator::Divide, 4.0),
    ];
    for (operator, expected) in cases {
        let calculation = perform(8.0, operator, 2.0).unwrap();
        assert_eq!(calculation.result(), expected, "{operator:?}");
        assert_eq!(calculation.operator(), operator);
    }
}

#[test]
fn keeps_the_id_and_operands() {
    let calculation = perform(8.0, Operator::Divide, 2.0).unwrap();

    assert_eq!(calculation.id(), CalculationId::from(ID));
    assert_eq!(
        (calculation.operand_a(), calculation.operand_b()),
        (8.0, 2.0)
    );
}

#[test]
fn rejects_division_by_zero_and_non_finite_numbers() {
    let (infinity, nan) = (f64::INFINITY, f64::NAN);
    let cases = [
        (1.0, Operator::Divide, 0.0, DomainError::DivisionByZero),
        (nan, Operator::Add, 1.0, DomainError::NonFiniteOperand),
        (1.0, Operator::Add, infinity, DomainError::NonFiniteOperand),
        (
            1e308,
            Operator::Multiply,
            1e10,
            DomainError::NonFiniteResult,
        ),
    ];
    for (a, operator, b, error) in cases {
        assert_eq!(perform(a, operator, b), Err(error), "{a} {operator:?} {b}");
    }
}

#[test]
fn restores_without_recomputing_but_checks_finiteness_again() {
    let id = CalculationId::from(ID);
    let restored = Calculation::restore(id, 8.0, Operator::Add, 2.0, 3.0).unwrap();
    let broken = Calculation::restore(id, 8.0, Operator::Add, 2.0, f64::INFINITY);

    assert_eq!(restored.result(), 3.0);
    assert_eq!(broken, Err(DomainError::NonFiniteResult));
}
