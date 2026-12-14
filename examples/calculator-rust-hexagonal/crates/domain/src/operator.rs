use crate::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl Operator {
    pub(crate) fn apply(self, a: f64, b: f64) -> Result<f64, DomainError> {
        match self {
            Self::Add => Ok(a + b),
            Self::Subtract => Ok(a - b),
            Self::Multiply => Ok(a * b),
            Self::Divide if b == 0.0 => Err(DomainError::DivisionByZero),
            Self::Divide => Ok(a / b),
        }
    }
}
