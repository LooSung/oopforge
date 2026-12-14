use std::time::SystemTime;

use uuid::Uuid;

use super::{OutboxMessage, PortError};

pub trait OutboxPort: Send + Sync {
    fn append(&self, message: OutboxMessage) -> Result<(), PortError>;

    fn unpublished(&self) -> Result<Vec<OutboxMessage>, PortError>;

    fn mark_published(&self, message_id: Uuid, published_at: SystemTime) -> Result<(), PortError>;

    fn published_at(&self, message_id: Uuid) -> Result<Option<SystemTime>, PortError>;
}
