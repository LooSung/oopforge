use std::time::SystemTime;

use domain::{Calculation, CalculationId, DomainError, Operator};

#[test]
fn performs_addition() {
    let before = SystemTime::now();

    let calculation =
        Calculation::perform(CalculationId::generate(), 2.0, Operator::Add, 3.0).unwrap();

    assert_eq!(calculation.result(), 5.0);
    assert!((before..=SystemTime::now()).contains(&calculation.performed_at()));
}

#[test]
fn applies_each_operator() {
    let cases = [
        (Operator::Add, 5.0),
        (Operator::Subtract, -1.0),
        (Operator::Multiply, 6.0),
        (Operator::Divide, 2.0 / 3.0),
    ];
    for (operator, expected) in cases {
        let calculation = Calculation::perform(CalculationId::generate(), 2.0, operator, 3.0);

        assert_eq!(calculation.unwrap().result(), expected, "{operator:?}");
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
fn a_non_finite_operand_is_rejected_even_when_the_result_is_finite() {
    let cases = [
        (1.0, Operator::Divide, f64::INFINITY),
        (f64::NAN, Operator::Add, 1.0),
        (f64::NEG_INFINITY, Operator::Multiply, 0.0),
    ];
    for (operand_a, operator, operand_b) in cases {
        let rejected =
            Calculation::perform(CalculationId::generate(), operand_a, operator, operand_b);

        assert_eq!(
            rejected.err(),
            Some(DomainError::NonFiniteOperand),
            "{operand_a} {operator:?} {operand_b}"
        );
    }
}

#[test]
fn an_id_reads_back_from_its_text_form() {
    let id = CalculationId::generate();

    assert_eq!(id.to_string().parse(), Ok(id));
    assert!("not-a-uuid".parse::<CalculationId>().is_err());
}
