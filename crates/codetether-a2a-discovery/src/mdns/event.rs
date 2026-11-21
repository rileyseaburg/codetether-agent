//! Routing for events emitted by the mDNS service browser.

use super::{DiscoveredPeer, known::Known, resolved};
use mdns_sd::ServiceEvent;
use tokio::sync::mpsc;

pub(super) fn keep_browsing(
    event: ServiceEvent,
    self_fullname: &str,
    self_port: u16,
    peer_tx: &mpsc::Sender<DiscoveredPeer>,
    known: &mut Known,
) -> bool {
    match event {
        ServiceEvent::SearchStarted(service) => {
            tracing::debug!(target: "codetether_agent::a2a::mdns::event", %service, "mDNS search started");
            true
        }
        ServiceEvent::ServiceFound(service, fullname) => {
            tracing::debug!(target: "codetether_agent::a2a::mdns::event", %service, %fullname, "mDNS service found");
            true
        }
        ServiceEvent::ServiceResolved(info) => {
            match resolved::peer(&info, self_fullname, self_port) {
                Some(peer) => {
                    known.remember(info.get_fullname(), &peer);
                    peer_tx.blocking_send(peer).is_ok()
                }
                None => true,
            }
        }
        ServiceEvent::ServiceRemoved(service, fullname) => {
            known.forget(&fullname);
            tracing::debug!(target: "codetether_agent::a2a::mdns::event", %service, %fullname, "mDNS service removed");
            true
        }
        ServiceEvent::SearchStopped(service) => {
            tracing::debug!(target: "codetether_agent::a2a::mdns::event", %service, "mDNS search stopped");
            true
        }
        unknown => {
            tracing::debug!(target: "codetether_agent::a2a::mdns::event", event = ?unknown, "Unknown mDNS service event");
            true
        }
    }
}
