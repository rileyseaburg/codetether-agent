//! Resolved peers that are re-announced until mDNS reports their removal.
//!
//! mdns-sd emits `ServiceResolved` only when a record is new, not when a live
//! peer refreshes its TTL. Liveness tracking needs periodic sightings, so the
//! browse loop replays every still-advertised peer on a fixed cadence.

use super::DiscoveredPeer;
use std::collections::HashMap;
use tokio::sync::mpsc;

/// Peers currently advertised, keyed by mDNS service fullname.
#[derive(Default)]
pub(super) struct Known(HashMap<String, DiscoveredPeer>);

impl Known {
    pub(super) fn remember(&mut self, fullname: &str, peer: &DiscoveredPeer) {
        self.0.insert(fullname.to_string(), peer.clone());
    }

    pub(super) fn forget(&mut self, fullname: &str) {
        self.0.remove(fullname);
    }

    /// Replay every advertised peer; returns `false` once the intake is gone.
    pub(super) fn resend(&self, peer_tx: &mpsc::Sender<DiscoveredPeer>) -> bool {
        self.0
            .values()
            .all(|peer| peer_tx.blocking_send(peer.clone()).is_ok())
    }
}

#[cfg(test)]
#[path = "known_tests.rs"]
mod tests;
