//! Discover well-known cluster CSI and CodeTether SPIRE Workload API sockets.

use std::path::{Path, PathBuf};

const CLUSTER_SOCKETS: [&str; 3] = [
    "/spiffe-workload-api/spire-agent.sock",
    "/tmp/spire-agent/public/spire-agent.sock",
    "/run/spire/sockets/agent.sock",
];

/// Locate an existing local SPIRE Workload API socket when none was explicitly passed.
///
/// Checks cluster CSI/DaemonSet mounts first, then `$HOME/.local/state/codetether/spire-federated/agent.sock`.
///
/// # Examples
/// ```
/// let _ = codetether_secrets::spiffe::default_socket_path();
/// ```
pub fn default_socket_path() -> Option<PathBuf> {
    for candidate in CLUSTER_SOCKETS {
        let path = Path::new(candidate);
        if path.exists() {
            return Some(path.to_path_buf());
        }
    }
    let home = std::env::var_os("HOME")?;
    let federated = PathBuf::from(home).join(".local/state/codetether/spire-federated/agent.sock");
    federated.exists().then_some(federated)
}
