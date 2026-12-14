use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEntry {
    correlation_id: String,
    action: &'static str,
    outcome: &'static str,
}

impl AuditEntry {
    pub fn correlation_id(&self) -> &str {
        &self.correlation_id
    }

    pub fn action(&self) -> &'static str {
        self.action
    }

    pub fn outcome(&self) -> &'static str {
        self.outcome
    }
}

#[derive(Debug, Default)]
pub struct InMemoryAuditAdapter {
    entries: Mutex<Vec<AuditEntry>>,
}

impl InMemoryAuditAdapter {
    pub fn record(&self, correlation_id: &str, action: &'static str, outcome: &'static str) {
        let correlation_id = correlation_id.to_owned();
        tracing::info!(%correlation_id, action, outcome, "audit");
        self.lock().push(AuditEntry {
            correlation_id,
            action,
            outcome,
        });
    }

    pub fn entries(&self) -> Vec<AuditEntry> {
        self.lock().clone()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<AuditEntry>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::AuditEntry;

    /// Rust has no reflection; this exhaustive pattern stops compiling when a field is added,
    /// so a new field gets a deliberate review for secrets.
    #[test]
    fn holds_only_the_correlation_id_action_and_outcome() {
        let entry = AuditEntry {
            correlation_id: "id".to_owned(),
            action: "calculation.create",
            outcome: "created",
        };

        let AuditEntry {
            correlation_id,
            action,
            outcome,
        } = entry;

        assert_eq!(
            (correlation_id.as_str(), action, outcome),
            ("id", "calculation.create", "created")
        );
    }
}
