//! Simple counters for pipeline stages (no backend lock-in).

/// Counters incremented by [`crate::FusionEngine`] and future adapters.
#[derive(Debug, Clone, Default)]
pub struct FusionMetrics {
    pub ingest_completed: u64,
    pub ingest_validation_rejected: u64,
    pub ingest_routing_rejected: u64,
}

impl FusionMetrics {
    pub fn on_ingest_completed(&mut self) {
        self.ingest_completed = self.ingest_completed.saturating_add(1);
    }

    pub fn on_ingest_validation_rejected(&mut self) {
        self.ingest_validation_rejected = self.ingest_validation_rejected.saturating_add(1);
    }

    pub fn on_ingest_routing_rejected(&mut self) {
        self.ingest_routing_rejected = self.ingest_routing_rejected.saturating_add(1);
    }
}
