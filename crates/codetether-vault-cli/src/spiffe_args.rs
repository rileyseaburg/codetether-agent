//! CLI arguments for SPIFFE Vault login and SPIRE Workload API inspection.

use clap::Args;
use std::path::PathBuf;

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
