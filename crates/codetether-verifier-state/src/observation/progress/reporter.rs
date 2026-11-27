//! Shared per-execution counters and monotonic clock ownership.
use super::ProgressSnapshot;
use crate::observation::ObservationStore;
use parking_lot::Mutex;
use std::{sync::Arc, time::Instant};
/// Metadata-only handle; dropping it does not spawn or cancel any execution.
/// Obtain it from a Ticket; late updates cannot replace a newer observation.
/// # Examples
/// ```
/// let store = std::sync::Arc::new(codetether_verifier_state::observation::ObservationStore::default());
/// let ticket = store.start();
/// ticket.progress().heartbeat();
/// ```
#[derive(Clone)]
pub struct ProgressReporter {
    pub(super) store: Arc<ObservationStore>,
    pub(super) id: String,
    pub(super) state: Arc<Mutex<State>>,
    pub(super) route: Option<codetether_tool_progress::MetadataSink>,
}
pub(super) struct State {
    pub snapshot: ProgressSnapshot,
    pub started: Instant,
    pub stage_started: Instant,
}
impl ProgressReporter {
    pub(crate) fn new(store: Arc<ObservationStore>, id: String) -> Self {
        let now = Instant::now();
        Self {
            store,
            id,
            route: codetether_tool_progress::current_metadata(),
            state: Arc::new(Mutex::new(State {
                snapshot: ProgressSnapshot::default(),
                started: now,
                stage_started: now,
            })),
        }
    }
}
