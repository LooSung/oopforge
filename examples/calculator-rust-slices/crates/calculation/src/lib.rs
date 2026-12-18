//! The calculation feature: performs a calculation and keeps it. Another feature reaches it
//! only through the composition crate.

mod app;
pub mod http;

pub use app::{CalculationError, CalculationService, prepare};
