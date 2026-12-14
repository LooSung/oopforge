use crate::CalculationPerformed;

/// An enum, not a trait object: a new event stops the dispatcher's `match` from compiling
/// until it is routed.
#[derive(Debug, Clone, PartialEq)]
pub enum DomainEvent {
    CalculationPerformed(CalculationPerformed),
}
