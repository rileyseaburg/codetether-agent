//! State models for one observed remote-agent conversation.

use codetether_provider_core::Message;
use serde_json::Value;

#[derive(Clone)]
pub(super) struct RemoteTurn {
    pub name: String,
    pub owner_session_id: Option<String>,
    pub turn_id: String,
    pub prompt: String,
    pub messages: Vec<Message>,
    pub activity: Vec<Value>,
    pub is_processing: bool,
    pub failed: bool,
}

/// Read-only remote-peer state used by the TUI bridge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteSnapshot {
    /// Discovered peer name.
    pub name: String,
    /// Retained user and assistant messages.
    pub message_count: usize,
    /// Whether a request is currently in flight.
    pub is_processing: bool,
    /// Whether the most recent request failed.
    pub failed: bool,
    /// Whether discovery still holds a callable route for the peer.
    pub reachable: bool,
}

/// Marks an observed remote turn failed if its future is cancelled.
pub struct RemoteTurnGuard {
    pub(super) name: String,
    pub owner_session_id: Option<String>,
    pub(super) turn_id: String,
    pub(super) settled: bool,
}

impl From<&RemoteTurn> for RemoteSnapshot {
    fn from(turn: &RemoteTurn) -> Self {
        Self {
            name: turn.name.clone(),
            message_count: turn.messages.len(),
            is_processing: turn.is_processing,
            failed: turn.failed,
            reachable: codetether_a2a_discovery::routes::get(&turn.name).is_some(),
        }
    }
}
