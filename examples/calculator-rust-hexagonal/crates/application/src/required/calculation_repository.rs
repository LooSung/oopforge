use domain::{Calculation, CalculationId};

use super::{OutboxMessage, PortError};

pub trait CalculationRepository: Send + Sync {
    /// Stores the calculation and its outbox messages in one commit. The adapter owns the
    /// transaction: an async task may resume on another thread, so a use case cannot hold one.
    fn save(&self, calculation: Calculation, outbox: Vec<OutboxMessage>) -> Result<(), PortError>;

    fn find_by_id(&self, id: CalculationId) -> Result<Option<Calculation>, PortError>;
}
