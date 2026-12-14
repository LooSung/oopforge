//! Depends on `thiserror` and `uuid` only; `crates/app/tests/boundaries.rs` keeps it that way.

mod calculation;
mod calculation_id;
mod domain_error;
mod operator;

pub use calculation::Calculation;
pub use calculation_id::CalculationId;
pub use domain_error::DomainError;
pub use operator::Operator;
