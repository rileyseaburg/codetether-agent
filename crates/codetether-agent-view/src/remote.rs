//! Project observed peer state into the shared agent view.
use crate::{AgentOrigin, AgentSnapshot};

pub(crate) fn remote(parent_session_id: Option<&str>) -> Vec<AgentSnapshot> {
    codetether_peer_agent::observation::snapshots(parent_session_id)
        .into_iter()
        .map(|peer| AgentSnapshot {
            id: peer.name.clone(),
            name: peer.name,
            instructions: mission(peer.reachable).to_string(),
            message_count: peer.message_count,
            depth: 0,
            is_processing: peer.is_processing,
            origin: AgentOrigin::lan_peer(),
            failed: peer.failed,
        })
        .collect()
}

/// Row summary: a peer that left discovery keeps its transcript but is
/// labelled offline so the roster does not present it as callable.
fn mission(reachable: bool) -> &'static str {
    if reachable {
        "Authenticated A2A LAN peer"
    } else {
        "A2A LAN peer offline (no longer discovered)"
    }
}

#[cfg(test)]
#[path = "remote_tests.rs"]
mod tests;
