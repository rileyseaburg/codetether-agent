//! SPIFFE-authenticated Vault access for agent tool calls.
//!
//! [`VaultTool`] exposes identity/status and redacted provider operations.
mod actions;
mod identity;
mod params;
mod schema;
mod secrets;
mod tool;

pub use tool::VaultTool;
