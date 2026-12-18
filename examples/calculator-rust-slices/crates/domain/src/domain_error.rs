use std::error::Error;
use std::fmt;

/// Written by hand: the domain crate lists no dependencies, so no `thiserror`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainError {
    DivisionByZero,
    NonFiniteOperand,
    NonFiniteResult,
}

impl fmt::Display for DomainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::DivisionByZero => "division by zero",
            Self::NonFiniteOperand => "an operand is not a finite number",
            Self::NonFiniteResult => "the result is not a finite number",
        })
    }
}

impl Error for DomainError {}

pub(crate) fn finite(value: f64, error: DomainError) -> Result<f64, DomainError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(error)
    }
}
