//! SPIFFE workload authentication and SPIRE server bundle synchronization.
//!
//! Fetches short-lived JWT-SVIDs and trust bundles from the local SPIRE agent
//! over the SPIFFE Workload API (`SPIFFE_ENDPOINT_SOCKET`) or from a rotated
//! `spiffe-helper` SVID file (`VAULT_SPIFFE_SVID_FILE`), verifies trust-domain
//! and signing-key alignment with the SPIRE server, and exchanges the SVID at
//! HashiCorp Vault (`auth/<mount>/login`) for a renewable Vault client token.

#[path = "acquire_dispatch.rs"]
mod acquire;
mod acquire_socket;
mod address;
mod bundle_set;
mod bundle_verify;
mod claims;
mod claims_decode;
mod config;
mod default_socket;
mod env;
mod id;
mod manager_connect;
mod manager_sync;
pub(crate) mod proto;
mod report;
mod socket;
mod source;
mod spiffe_login;
mod sync_file;
#[cfg(test)]
mod tests;
#[cfg(all(test, unix))]
mod wire_tests;
mod workload;
#[cfg(unix)]
mod workload_bundles;
#[cfg(unix)]
mod workload_channel;
#[cfg(unix)]
mod workload_select;
#[cfg(unix)]
mod workload_unix;

pub use address::normalize_vault_address;
pub use config::SpiffeAuth;
pub use default_socket::default_socket_path;
pub use env::configured;
pub use id::{SpiffeIdentity, parse_spiffe_id, validate_trust_domain};
pub use report::{SpiffeSyncReport, inspect};
pub use socket::parse_socket_endpoint;
pub use source::SpiffeSource;
