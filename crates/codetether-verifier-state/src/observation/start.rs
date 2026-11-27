//! Admission of one latest execution; identity and progress start together.
use super::{Observation, ObservationStore, RunState, Ticket};
use chrono::Utc;
use std::sync::Arc;
impl ObservationStore {
    /// Start a new latest attempt and return its identity-preserving ticket.
    pub fn start(self: &Arc<Self>) -> Ticket {
        let mut latest = self.0.write();
        let record = Observation {
            verification_id: format!("goal-verifier-{}", uuid::Uuid::new_v4()),
            identity_source: "harness_provider_resolution",
            requested_model: None,
            resolved_provider: None,
            resolved_model: None,
            state: RunState::Resolving,
            started_at: Utc::now(),
            finished_at: None,
            progress: super::ProgressSnapshot::default(),
        };
        *latest = Some(record.clone());
        Ticket {
            progress: super::ProgressReporter::new(
                Arc::clone(self),
                record.verification_id.clone(),
            ),
            store: Arc::clone(self),
            record,
        }
    }
}
