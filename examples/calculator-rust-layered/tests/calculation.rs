use calculator::domain::{Calculation, CalculationId, DomainError, Operator};

#[test]
fn performs_addition() {
    let calculation =
        Calculation::perform(CalculationId::generate(), 2.0, Operator::Add, 3.0).unwrap();

    assert_eq!(calculation.result(), 5.0);
}

#[test]
fn performs_subtraction_multiplication_and_division() {
    let cases = [
        (Operator::Subtract, 4.0),
        (Operator::Multiply, 12.0),
        (Operator::Divide, 3.0),
    ];
    for (operator, expected) in cases {
        let calculation =
            Calculation::perform(CalculationId::generate(), 6.0, operator, 2.0).unwrap();

        assert_eq!(calculation.result(), expected, "{operator:?}");
    }
}

#[test]
fn divide_by_zero_is_rejected() {
    let rejected = Calculation::perform(CalculationId::generate(), 1.0, Operator::Divide, 0.0);

    assert_eq!(rejected.err(), Some(DomainError::DivisionByZero));
}

#[test]
fn an_overflowing_result_is_rejected() {
    let rejected = Calculation::perform(CalculationId::generate(), 1e308, Operator::Multiply, 10.0);

    assert_eq!(rejected.err(), Some(DomainError::NonFiniteResult));
}

#[test]
fn a_non_finite_operand_is_rejected() {
    let cases = [
        (1.0, Operator::Divide, f64::INFINITY),
        (f64::NEG_INFINITY, Operator::Add, 1.0),
        (f64::NAN, Operator::Subtract, 1.0),
        (1.0, Operator::Multiply, f64::NAN),
    ];
    for (a, operator, b) in cases {
        let rejected = Calculation::perform(CalculationId::generate(), a, operator, b);

        assert_eq!(
            rejected.err(),
            Some(DomainError::NonFiniteOperand),
            "{a} {operator:?} {b}"
        );
    }
}
