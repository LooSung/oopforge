//! The business rules. No framework crate is imported here; `tests/architecture.rs` checks it.

mod calculation;
mod calculation_id;
mod domain_error;
mod operator;

pub use calculation::Calculation;
pub use calculation_id::CalculationId;
pub use domain_error::DomainError;
pub use operator::Operator;
