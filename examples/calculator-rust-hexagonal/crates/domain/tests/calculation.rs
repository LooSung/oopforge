use domain::{Calculation, CalculationId, DomainError, DomainEvent, Operator};

#[test]
fn performs_addition() {
    let mut calculation =
        Calculation::perform(CalculationId::generate(), 2.0, Operator::Add, 3.0).unwrap();

    assert_eq!(calculation.result(), 5.0);

    let events = calculation.take_events();
    let [DomainEvent::CalculationPerformed(event)] = events.as_slice() else {
        panic!("expected one CalculationPerformed, got {events:?}");
    };
    assert_eq!(event.calculation_id(), calculation.id());
    assert_eq!(event.result(), 5.0);
    assert!(calculation.take_events().is_empty());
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
