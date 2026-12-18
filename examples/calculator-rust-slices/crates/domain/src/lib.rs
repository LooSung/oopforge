//! The shared domain: rules every feature uses, with no dependencies at all.
//! `crates/server/tests/boundaries.rs` keeps it that way, dev-dependencies included.

mod calculation;
mod calculation_id;
mod domain_error;
mod operator;
mod register;

pub use calculation::Calculation;
pub use calculation_id::{CalculationId, ParseCalculationIdError};
pub use domain_error::DomainError;
pub use operator::Operator;
pub use register::Register;
