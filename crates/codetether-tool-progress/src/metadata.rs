//! Invocation-owned metadata delivery; never look up routing by model input.
use serde_json::Value;
use std::sync::{Arc, RwLock};

/// Cloneable route captured inside a runtime-owned metadata scope.
/// The callback must be nonblocking and must not close or reenter its scope.
/// Closing the scope invalidates every clone, including handles in other tasks.
/// # Examples
/// ```
/// let sink = codetether_tool_progress::MetadataSink::new(|value| assert!(value.is_object()));
/// sink.send(serde_json::json!({"stage": "queued"}));
/// ```
#[derive(Clone)]
pub struct MetadataSink(Arc<Route>);
struct Route {
    active: RwLock<bool>,
    send: Box<dyn Fn(Value) + Send + Sync>,
}
impl MetadataSink {
    /// Create a fresh route; use it for exactly one invocation scope.
    /// # Arguments
    /// * `send` - Nonblocking transport callback, not an execution callback.
    /// # Returns
    /// A handle which the scope invalidates on return or cancellation.
    pub fn new(send: impl Fn(Value) + Send + Sync + 'static) -> Self {
        Self(Arc::new(Route {
            active: RwLock::new(true),
            send: Box::new(send),
        }))
    }
    /// Deliver metadata while the owning scope remains active.
    /// # Arguments
    /// * `value` - Already-redacted metadata; never raw verifier output.
    /// # Returns
    /// Nothing; a closed or poisoned route silently discards the event.
    /// # Panics
    /// Propagates a panic from the caller-supplied transport callback.
    pub fn send(&self, value: Value) {
        if let Ok(active) = self.0.active.read()
            && *active
        {
            (self.0.send)(value);
        }
    }
    pub(crate) fn close(&self) {
        if let Ok(mut active) = self.0.active.write() {
            *active = false;
        }
    }
}
