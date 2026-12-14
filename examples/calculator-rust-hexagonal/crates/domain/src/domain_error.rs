#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    #[error("division by zero")]
    DivisionByZero,
    #[error("an operand is not a finite number")]
    NonFiniteOperand,
    #[error("the result is not a finite number")]
    NonFiniteResult,
}
