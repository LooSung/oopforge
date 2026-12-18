use crate::DomainError;
use crate::domain_error::finite;

/// The calculator's memory register, a state machine: each variant carries only its own
/// state's data, and a transition is a function without I/O.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Register {
    Empty,
    Holding(f64),
}

impl Register {
    /// M+: an empty register starts from the amount.
    pub fn plus(self, amount: f64) -> Result<Self, DomainError> {
        let amount = finite(amount, DomainError::NonFiniteOperand)?;
        let sum = match self {
            Self::Empty => amount,
            Self::Holding(value) => value + amount,
        };
        finite(sum, DomainError::NonFiniteResult).map(Self::Holding)
    }

    /// For the feature's private `app::db` only. A `REAL` column stores an infinity, so the
    /// finite check runs again.
    pub fn restore(stored: Option<f64>) -> Result<Self, DomainError> {
        match stored {
            None => Ok(Self::Empty),
            Some(value) => finite(value, DomainError::NonFiniteResult).map(Self::Holding),
        }
    }

    pub fn value(self) -> Option<f64> {
        match self {
            Self::Empty => None,
            Self::Holding(value) => Some(value),
        }
    }
}
