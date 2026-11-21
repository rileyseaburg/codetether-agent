//! Start the shared peer intake, then advertise over mDNS when available.
use super::*;
pub(super) fn start(
    bus: &Arc<AgentBus>,
    agent_name: &String,
    effective_port: u16,
    mdns_bind_addrs: Vec<IpAddr>,
    collaboration_token: &String,
    peer_tx: mpsc::Sender<DiscoveredPeer>,
    peer_rx: mpsc::Receiver<DiscoveredPeer>,
    public_url: &String,
    auto_introduce: bool,
    hooks: StartupHooks,
) -> (Option<mdns::MdnsHandle>, Option<JoinHandle<()>>) {
    // The intake serves both mDNS and UDP broadcast discovery, so it must
    // run even when mDNS fails; otherwise UDP beacons are never consumed.
    let intake = tokio::spawn(mdns_intake_loop(
        Arc::clone(bus),
        peer_rx,
        public_url.clone(),
        agent_name.clone(),
        auto_introduce,
        hooks.ledger_path,
    ));
    let handle = mdns::announce_and_browse(
        agent_name,
        effective_port,
        mdns_bind_addrs,
        collaboration_token,
        peer_tx,
        hooks.application_version,
    )
    .inspect_err(|error| {
        tracing::warn!(target: "codetether_agent::a2a::spawn",
            agent = %agent_name,
            %error,
            "mDNS unavailable; relying on LAN broadcast and explicit --peer seeds"
        );
    })
    .ok();
    (handle, Some(intake))
}
