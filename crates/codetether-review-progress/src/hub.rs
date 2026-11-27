//! Shared state for bounded publication and retained current snapshots.
use crate::{Id, ProgressEvent, entry::Entry};
use parking_lot::Mutex;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::broadcast;

/// Cloneable in-memory emitter; authoritative durable state belongs elsewhere.
/// Every publication and broadcast send is serialized under a short mutex.
/// Terminal snapshots consume capacity until explicitly released after handoff.
/// # Examples
/// ```
/// use codetether_review_progress::{Id, ProgressHub};
/// let hub = ProgressHub::new(32, 128).unwrap();
/// let _receiver = hub.subscribe();
/// hub.admit(Id::new("review").unwrap(), Id::new("task").unwrap()).unwrap();
/// ```
#[derive(Clone)]
pub struct ProgressHub {
    pub(crate) inner: Arc<Mutex<State>>,
    pub(crate) sender: broadcast::Sender<ProgressEvent>,
}
pub(crate) struct State {
    pub entries: HashMap<Id, Entry>,
    pub limit: usize,
    pub driver_active: bool,
}
