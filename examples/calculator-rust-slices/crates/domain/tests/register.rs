use domain::{DomainError, Register};

#[test]
fn an_empty_register_starts_from_the_amount() {
    assert_eq!(Register::Empty.value(), None);
    assert_eq!(Register::Empty.plus(4.0), Ok(Register::Holding(4.0)));
}

#[test]
fn a_holding_register_adds_the_amount() {
    assert_eq!(
        Register::Holding(4.0).plus(-1.5),
        Ok(Register::Holding(2.5))
    );
    assert_eq!(Register::Holding(2.5).value(), Some(2.5));
}

#[test]
fn rejects_a_non_finite_amount_or_sum() {
    let cases = [
        (Register::Empty, f64::NAN, DomainError::NonFiniteOperand),
        (
            Register::Holding(1.0),
            f64::INFINITY,
            DomainError::NonFiniteOperand,
        ),
        (
            Register::Holding(1e308),
            1e308,
            DomainError::NonFiniteResult,
        ),
    ];
    for (register, amount, error) in cases {
        assert_eq!(register.plus(amount), Err(error), "{register:?} + {amount}");
    }
}
