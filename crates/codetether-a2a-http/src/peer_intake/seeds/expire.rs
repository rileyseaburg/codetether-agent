//! Removal of a configured seed peer that stopped answering.
use super::*;

/// Retire `name` and forget its endpoint so the next successful poll is
/// announced (and introduced) as a fresh discovery.
pub(super) async fn expire(
    bus: &Arc<AgentBus>,
    discovered: &Mutex<HashSet<String>>,
    name: &str,
    endpoint: &str,
    agent_name: &str,
) {
    discovered
        .lock()
        .await
        .remove(endpoint.trim_end_matches('/'));
    presence::retire(bus, name);
    tracing::info!(target: "codetether_agent::a2a::spawn",
        agent = %agent_name,
        peer_name = %name,
        endpoint = %endpoint,
        "A2A seed peer removed (unreachable)"
    );
}
