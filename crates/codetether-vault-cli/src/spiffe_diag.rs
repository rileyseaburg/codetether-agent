//! Read-only diagnostics and recovery guidance for local SPIRE Workload API sockets.

use anyhow::Error;
use serde::Serialize;
use std::{
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    time::Duration,
};

/// Observed state of a local SPIRE Workload API socket path.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SocketState {
    /// Socket exists and accepts Unix stream connections.
    Healthy,
    /// Socket path exists on disk, but connecting returned `ConnectionRefused` (stale socket / stopped agent).
    StaleConnectionRefused,
    /// Socket path does not exist on disk.
    Missing,
    /// Current user lacks permission to inspect or connect to the socket.
    PermissionDenied,
    /// Path exists, but is not a Unix domain socket.
    NotASocket,
    /// Unexpected OS-level error while probing the socket.
    Other(String),
}

impl SocketState {
    /// Human-readable one-line description of the socket state.
    pub(crate) fn summary(&self) -> String {
        match self {
            Self::Healthy => "healthy (accepting connections)".into(),
            Self::StaleConnectionRefused => {
                "stale socket (connection refused — local spire-agent is not running, common after a reboot)".into()
            }
            Self::Missing => "missing (socket file does not exist)".into(),
            Self::PermissionDenied => "permission denied".into(),
            Self::NotASocket => "path exists but is not a Unix socket".into(),
            Self::Other(detail) => format!("unreachable ({detail})"),
        }
    }
}

/// Probe a local SPIRE socket path without mutating files or starting processes.
pub(crate) fn probe_socket_path(path: &Path) -> SocketState {
    let meta = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return SocketState::Missing,
        Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => {
            return SocketState::PermissionDenied;
        }
        Err(err) => return SocketState::Other(err.to_string()),
    };

    #[cfg(unix)]
    {
        use std::os::unix::{fs::FileTypeExt, net::UnixStream};
        if !meta.file_type().is_socket() {
            return SocketState::NotASocket;
        }
        match UnixStream::connect(path) {
            Ok(_) => SocketState::Healthy,
            Err(err) if err.kind() == std::io::ErrorKind::ConnectionRefused => {
                SocketState::StaleConnectionRefused
            }
            Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => {
                SocketState::PermissionDenied
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => SocketState::Missing,
            Err(err) => SocketState::Other(err.to_string()),
        }
    }

    #[cfg(not(unix))]
    {
        let _ = meta;
        SocketState::Other("Unix domain sockets are not supported on this platform".into())
    }
}

/// Default per-user state directory for the local federated CodeTether SPIRE agent.
pub(crate) fn default_state_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("CODETETHER_SPIRE_STATE_DIR")
        && !dir.trim().is_empty()
    {
        return Some(PathBuf::from(dir));
    }
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join(".local/state/codetether/spire-federated"))
}

/// Locate the `spire-agent` executable from explicit override, env, PATH, or local share installs.
pub(crate) fn detect_agent_bin(override_bin: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = override_bin
        && is_executable_file(path)
    {
        return Some(path.to_path_buf());
    }
    if let Ok(path) = std::env::var("CODETETHER_SPIRE_AGENT_BIN")
        && !path.trim().is_empty()
    {
        let candidate = PathBuf::from(path);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
    }
    if let Ok(path) = which::which("spire-agent") {
        return Some(path);
    }
    let home = std::env::var_os("HOME")?;
    let base = PathBuf::from(home).join(".local/share/spotlessbinco/spire");
    let mut candidates = Vec::new();
    if let Ok(entries) = std::fs::read_dir(base) {
        for entry in entries.flatten() {
            let bin = entry.path().join("bin/spire-agent");
            if is_executable_file(&bin) {
                candidates.push((entry.file_name().to_string_lossy().into_owned(), bin));
            }
        }
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates.into_iter().next().map(|(_, path)| path)
}

/// Locate `kubectl` on `PATH`.
pub(crate) fn detect_kubectl_bin() -> Option<PathBuf> {
    which::which("kubectl").ok()
}

/// Detect the preferred Kubernetes context without mutating kubeconfig.
pub(crate) fn detect_kube_context(
    override_ctx: Option<&str>,
    kubectl: Option<&Path>,
) -> Option<String> {
    if let Some(ctx) = override_ctx.map(str::trim).filter(|s| !s.is_empty()) {
        return Some(ctx.to_owned());
    }
    if let Ok(ctx) = std::env::var("CODETETHER_SPIRE_KUBE_CONTEXT")
        && !ctx.trim().is_empty()
    {
        return Some(ctx.trim().to_owned());
    }
    let kubectl = kubectl?;
    if let Ok(out) = std::process::Command::new(kubectl)
        .args(["config", "get-contexts", "-o", "name"])
        .output()
        && out.status.success()
    {
        let names = String::from_utf8_lossy(&out.stdout);
        if names
            .lines()
            .any(|line| line.trim() == "kubernetes-admin@cluster.local")
        {
            return Some("kubernetes-admin@cluster.local".into());
        }
    }
    let out = std::process::Command::new(kubectl)
        .args(["config", "current-context"])
        .output()
        .ok()?;
    if out.status.success() {
        let current = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        if !current.is_empty() {
            return Some(current);
        }
    }
    None
}

/// Check whether `127.0.0.1:<port>` accepts TCP connections right now.
pub(crate) fn tcp_port_open(port: u16) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&addr, Duration::from_millis(300)).is_ok()
}

/// Check whether `systemctl --user` is available and responsive on this host.
pub(crate) fn systemd_user_available() -> bool {
    #[cfg(target_os = "linux")]
    {
        let Ok(systemctl) = which::which("systemctl") else {
            return false;
        };
        std::process::Command::new(systemctl)
            .args(["--user", "show-environment"])
            .output()
            .is_ok_and(|out| out.status.success())
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// Return whether an error chain indicates a SPIRE Workload API socket or source failure.
pub(crate) fn is_spire_socket_error(err: &Error) -> bool {
    err.chain().any(|cause| {
        let text = cause.to_string();
        text.contains("SPIRE Workload API socket")
            || text.contains("Pass --socket (or set SPIFFE_ENDPOINT_SOCKET)")
            || text.contains("SPIFFE Workload API")
            || text.contains("SPIRE bundle")
    })
}

/// Build targeted recovery steps for a SPIRE Workload API failure instead of generic token hints.
pub(crate) fn spire_recovery_guidance(err: &Error) -> String {
    let full = format!("{err:#}");
    let refused = full.contains("Connection refused") || full.contains("os error 111");
    let missing = full.contains("No such file")
        || full.contains("os error 2")
        || full.contains("Pass --socket");
    let headline = if refused {
        "Local SPIRE Workload API socket refused the connection (stale socket — spire-agent is not running, common after a reboot)."
    } else if missing {
        "No active SPIRE Workload API socket was found."
    } else {
        "SPIRE Workload API inspection or authentication failed."
    };
    format!(
        "{headline}\n\
         SPIRE recovery steps (no external script required):\n  \
           1. codetether vault spiffe doctor\n     \
              Inspect socket state, spire-agent binary, port-forward, and saved Vault profile.\n  \
           2. codetether vault spiffe setup\n     \
              Guided walkthrough to start/recover the local SPIRE agent (and optionally enable systemd --user auto-start).\n  \
           3. codetether vault status\n     \
              Confirm authenticated is true and bundle_synced is true.\n\n\
         Switching away from SPIFFE? Use 'codetether vault identity setup' or 'codetether vault login device|token'."
    )
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}
