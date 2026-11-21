//! Background mDNS browse-loop lifecycle.

use super::{DiscoveredPeer, SERVICE_TYPE, event, known::Known};
use anyhow::{Context, Result};
use mdns_sd::ServiceDaemon;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::mpsc;

/// Cadence for replaying still-advertised peers so their liveness refreshes.
/// Kept below the intake's 90-second peer TTL with room for a missed cycle.
const REANNOUNCE_INTERVAL: Duration = Duration::from_secs(20);

pub(super) fn start(
    daemon: &Arc<ServiceDaemon>,
    self_fullname: String,
    self_port: u16,
    peer_tx: mpsc::Sender<DiscoveredPeer>,
) -> Result<()> {
    let receiver = daemon
        .browse(SERVICE_TYPE)
        .context("Failed to start mDNS browse")?;
    tokio::task::spawn_blocking(move || {
        let mut known = Known::default();
        let mut deadline = Instant::now() + REANNOUNCE_INTERVAL;
        loop {
            let keep = match receiver.recv_deadline(deadline) {
                Ok(found) => {
                    event::keep_browsing(found, &self_fullname, self_port, &peer_tx, &mut known)
                }
                // A stopped daemon disconnects the channel before the deadline.
                Err(_) if Instant::now() < deadline => false,
                Err(_) => {
                    deadline = Instant::now() + REANNOUNCE_INTERVAL;
                    known.resend(&peer_tx)
                }
            };
            if !keep {
                break;
            }
        }
    });
    Ok(())
}
