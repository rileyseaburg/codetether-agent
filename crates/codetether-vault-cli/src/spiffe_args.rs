//! CLI arguments for SPIFFE Vault login, SPIRE inspection, diagnostics, and guided setup.

use clap::{Args, Subcommand};
use std::path::PathBuf;

/// Top-level arguments for `codetether vault spiffe`.
///
/// Running `codetether vault spiffe` without a subcommand inspects the live SPIRE Workload API
/// (backward-compatible with existing scripts and documentation).
#[derive(Args, Debug, Clone)]
pub(crate) struct SpiffeArgs {
    /// Optional SPIFFE subcommand (`status`, `doctor`, or `setup`); defaults to `status`.
    #[command(subcommand)]
    pub action: Option<SpiffeAction>,
    /// Inspection flags used when no subcommand is given.
    #[command(flatten)]
    pub status: SpiffeStatusArgs,
}

/// Subcommands under `codetether vault spiffe`.
#[derive(Subcommand, Debug, Clone)]
pub(crate) enum SpiffeAction {
    /// Inspect live SPIFFE workload identity and SPIRE server bundle synchronization.
    #[command(after_help = super::help::SPIFFE)]
    Status(SpiffeStatusArgs),
    /// Diagnose local SPIRE socket, agent binary, port-forward, and Vault profile health.
    #[command(after_help = super::help::SPIFFE)]
    Doctor(SpiffeDoctorArgs),
    /// Guided walkthrough to start, recover, or enroll the local SPIRE workload agent.
    #[command(after_help = super::help::SPIFFE)]
    Setup(SpiffeSetupArgs),
}

/// Non-secret arguments for `codetether vault login spiffe`.
#[derive(Args, Debug, Clone)]
pub(crate) struct SpiffeLoginArgs {
    /// Vault auth mount configured to verify SPIRE JWT-SVIDs.
    #[arg(long, env = "VAULT_AUTH_MOUNT", default_value = "spiffe")]
    pub mount: String,
    /// App-scoped Vault role bound to the workload's SPIFFE ID (falls back to `VAULT_ROLE`).
    #[arg(long, env = "VAULT_SPIFFE_ROLE")]
    pub role: Option<String>,
    /// Audience requested in the SPIRE JWT-SVID.
    #[arg(long, env = "VAULT_SPIFFE_AUDIENCE", default_value = "vault")]
    pub audience: String,
    /// SPIFFE Workload API Unix socket (`unix:///path/to/spire-agent.sock`).
    #[arg(long, env = "SPIFFE_ENDPOINT_SOCKET")]
    pub socket: Option<String>,
    /// Rotated JWT-SVID file path when `spiffe-helper` is used instead of a socket.
    #[arg(long, env = "VAULT_SPIFFE_SVID_FILE")]
    pub svid_file: Option<PathBuf>,
    /// Expected SPIRE server trust domain (for example `codetether.io`).
    #[arg(long, env = "SPIFFE_TRUST_DOMAIN")]
    pub trust_domain: Option<String>,
    /// Optional explicit `spiffe://` workload ID to request and verify.
    #[arg(long, env = "CODETETHER_SPIFFE_ID")]
    pub spiffe_id: Option<String>,
}

/// Non-secret arguments for `codetether vault spiffe` synchronization checks.
#[derive(Args, Debug, Clone)]
pub(crate) struct SpiffeStatusArgs {
    /// Audience requested when probing the SPIRE Workload API.
    #[arg(long, env = "VAULT_SPIFFE_AUDIENCE", default_value = "vault")]
    pub audience: String,
    /// SPIFFE Workload API Unix socket (`unix:///path/to/spire-agent.sock`).
    #[arg(long, env = "SPIFFE_ENDPOINT_SOCKET")]
    pub socket: Option<String>,
    /// Rotated JWT-SVID file path when `spiffe-helper` is used instead of a socket.
    #[arg(long, env = "VAULT_SPIFFE_SVID_FILE")]
    pub svid_file: Option<PathBuf>,
    /// Expected SPIRE server trust domain (for example `codetether.io`).
    #[arg(long, env = "SPIFFE_TRUST_DOMAIN")]
    pub trust_domain: Option<String>,
    /// Optional explicit `spiffe://` workload ID to verify.
    #[arg(long, env = "CODETETHER_SPIFFE_ID")]
    pub spiffe_id: Option<String>,
}

/// Arguments for read-only local SPIRE diagnostics (`codetether vault spiffe doctor`).
#[derive(Args, Debug, Clone)]
pub(crate) struct SpiffeDoctorArgs {
    /// Socket, SVID file, audience, and optional identity pins to check.
    #[command(flatten)]
    pub status: SpiffeStatusArgs,
    /// Emit machine-readable JSON instead of human-readable diagnostics.
    #[arg(long)]
    pub json: bool,
    /// Local port used to forward traffic to the cluster SPIRE server.
    #[arg(long, env = "CODETETHER_SPIRE_FORWARD_PORT", default_value_t = 18082)]
    pub forward_port: u16,
    /// Local SPIRE agent state directory to inspect.
    #[arg(long, env = "CODETETHER_SPIRE_STATE_DIR")]
    pub state_dir: Option<PathBuf>,
    /// Explicit path to the `spire-agent` binary.
    #[arg(long, env = "CODETETHER_SPIRE_AGENT_BIN")]
    pub agent_bin: Option<PathBuf>,
    /// Kubernetes context hosting the SPIRE server.
    #[arg(long, env = "CODETETHER_SPIRE_KUBE_CONTEXT")]
    pub kube_context: Option<String>,
}

/// Arguments for guided local SPIRE agent setup/recovery (`codetether vault spiffe setup`).
#[derive(Args, Debug, Clone)]
pub(crate) struct SpiffeSetupArgs {
    /// Local SPIRE agent state directory (defaults to `$HOME/.local/state/codetether/spire-federated`).
    #[arg(long, env = "CODETETHER_SPIRE_STATE_DIR")]
    pub state_dir: Option<PathBuf>,
    /// Explicit path to the `spire-agent` binary.
    #[arg(long, env = "CODETETHER_SPIRE_AGENT_BIN")]
    pub agent_bin: Option<PathBuf>,
    /// Kubernetes context hosting the SPIRE server.
    #[arg(long, env = "CODETETHER_SPIRE_KUBE_CONTEXT")]
    pub kube_context: Option<String>,
    /// Kubernetes namespace containing `spire-server`.
    #[arg(long, default_value = "spire")]
    pub namespace: String,
    /// SPIRE server pod name used for bundle sync, entry checks, and join tokens.
    #[arg(long, default_value = "spire-server-0")]
    pub server_pod: String,
    /// SPIRE server service forwarded to localhost.
    #[arg(long, default_value = "svc/spire-server")]
    pub server_service: String,
    /// Local TCP port forwarded to `svc/spire-server:443`.
    #[arg(long, env = "CODETETHER_SPIRE_FORWARD_PORT", default_value_t = 18082)]
    pub forward_port: u16,
    /// SPIRE trust domain (prefilled from saved identity or existing `agent.conf`).
    #[arg(long, env = "SPIFFE_TRUST_DOMAIN")]
    pub trust_domain: Option<String>,
    /// Audience used when verifying live JWT-SVID minting after startup.
    #[arg(long, env = "VAULT_SPIFFE_AUDIENCE", default_value = "vault")]
    pub audience: String,
    /// Install/enable `systemd --user` units so the agent survives reboots (Linux).
    #[arg(long)]
    pub systemd: bool,
    /// Accept detected defaults and run without interactive prompts.
    #[arg(long)]
    pub yes: bool,
}
