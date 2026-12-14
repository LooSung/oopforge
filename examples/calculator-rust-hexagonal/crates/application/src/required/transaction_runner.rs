use super::PortError;

/// Boxed, so `TransactionRunner` stays usable as `dyn TransactionRunner`; a generic
/// `run<T>` would not be.
pub type TransactionWork<'a> = Box<dyn FnOnce() -> Result<(), PortError> + 'a>;

pub trait TransactionRunner: Send + Sync {
    fn run(&self, work: TransactionWork<'_>) -> Result<(), PortError>;
}
