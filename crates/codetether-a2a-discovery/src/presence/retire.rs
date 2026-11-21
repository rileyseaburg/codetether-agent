//! Discovery presence retire operation.
use super::*;

/// Forget a peer everywhere: route table, bus registry and frontends.
///
/// Broadcasts `AgentShutdown` so rosters (for example the TUI agent list)
/// drop the peer. Used by mDNS expiry and by explicit-seed expiry so both
/// discovery sources remove a dead peer the same way.
/// # Arguments
/// * `bus` - Bus and registry holding the peer.
/// * `name` - Card name of the peer to forget.
/// # Returns
/// Unit after the peer is removed and the shutdown is broadcast.
/// # Examples
/// ```rust,no_run
/// # fn example(bus: std::sync::Arc<codetether_bus_core::AgentBus>) {
/// codetether_a2a_discovery::presence::retire(&bus, "peer");
/// assert!(codetether_a2a_discovery::routes::get("peer").is_none());
/// # }
/// ```
pub fn retire(bus: &Arc<AgentBus>, name: &str) {
    crate::routes::remove(name);
    bus.registry.deregister(name);
    bus.handle("a2a-discovery").send(
        "broadcast",
        BusMessage::AgentShutdown {
            agent_id: name.to_string(),
        },
    );
}
