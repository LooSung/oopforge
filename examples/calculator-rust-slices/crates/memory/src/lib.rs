//! The memory feature: the calculator's memory register and M+. It needs a calculation's
//! result and names no calculation crate: it owns the `CalculationResults` contract, and the
//! composition crate implements it.

mod app;
pub mod http;

pub use app::{CalculationResults, LookupFailed, MemoryError, MemoryService, prepare};
