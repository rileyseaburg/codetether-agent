//! Shared owner state; journal state remains authoritative.
use crate::{Limits, Runner, fair_slots::FairSlots};
use std::{collections::HashMap, fs::File, path::PathBuf, sync::Arc};
use tokio::sync::{Mutex, Semaphore, watch};

/// Long-lived owner for durable review jobs.
/// # Examples
/// ```no_run
/// # fn example(runner: std::sync::Arc<dyn codetether_review_coordinator::Runner>) {
/// let owner = codetether_review_coordinator::Coordinator::new(runner, Default::default());
/// # }
/// ```
#[derive(Clone)]
pub struct Coordinator(pub(crate) Arc<Inner>);
pub(crate) struct Inner {
    pub runner: Arc<dyn Runner>,
    pub limits: Limits,
    pub slots: FairSlots,
    pub queued: Arc<Semaphore>,
    pub admission: Mutex<()>,
    pub owners: Mutex<HashMap<PathBuf, File>>,
    pub active: Mutex<HashMap<(PathBuf, String), watch::Sender<bool>>>,
    pub progress: codetether_review_progress::ProgressHub,
    pub heartbeat: Mutex<Option<codetether_review_progress::Heartbeat>>,
}
impl Coordinator {
    /// Create a process-lifetime owner with operator-selected limits.
    /// Zero capacity fails closed at admission rather than increasing limits.
    pub fn new(runner: Arc<dyn Runner>, limits: Limits) -> Self {
        Self(Arc::new(Inner {
            runner,
            limits,
            slots: FairSlots::new(limits.workers),
            queued: Arc::new(Semaphore::new(limits.queued)),
            admission: Mutex::new(()),
            owners: Mutex::new(HashMap::new()),
            active: Mutex::new(HashMap::new()),
            progress: codetether_review_progress::ProgressHub::new(
                limits.queued.saturating_add(limits.workers).clamp(1, 4096),
                256,
            )
            .expect("bounded progress capacity"),
            heartbeat: Mutex::new(None),
        }))
    }
}
