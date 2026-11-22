//! Caller-supplied authorized subprocess connection setup.
use anyhow::Result;
use codetether_mcp_core::registry::RegistryClient;
use std::{future::Future, sync::Arc};
/// Client operations plus caller-owned subprocess connection authorization.
/// # Implementors
/// Native MCP clients implement this alongside RegistryClient.
pub trait ConnectionClient: RegistryClient + Sized {
    /// Read persistent definitions for an optional workspace; never launches a server.
    /// # Errors
    /// Returns configuration read or parse errors.
    fn configured_servers(
        _workspace: Option<&std::path::Path>,
    ) -> impl Future<
        Output = Result<
            std::collections::BTreeMap<String, codetether_mcp_core::config::ServerConfig>,
        >,
    > + Send {
        async { Ok(Default::default()) }
    }
    /// Connect using the caller's existing subprocess policy.
    /// # Errors
    /// Returns authorization, process startup or initialization failures.
    fn connect_subprocess(
        command: &str,
        args: &[&str],
    ) -> impl Future<Output = Result<Arc<Self>>> + Send;
}
