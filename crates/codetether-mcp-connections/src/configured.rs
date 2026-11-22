//! Explicit connection of saved server definitions, reloaded on reconnect.
use super::{ConnectionClient, Connections};
use anyhow::{Context, Result, ensure};

impl<C: ConnectionClient> Connections<C> {
    /// Reload a configured server and connect through normal authorization.
    /// # Arguments
    /// * `name` — Key in the effective configuration's `[mcp.servers]` map.
    /// # Returns
    /// Number of advertised tools; replaces an existing connection on success.
    /// # Errors
    /// Returns configuration, disabled/missing server, approval or connection errors.
    /// # Examples
    /// ```no_run
    /// # async fn example<C: codetether_mcp_connections::ConnectionClient>(r: &codetether_mcp_connections::Connections<C>) -> anyhow::Result<()> {
    /// r.connect_configured("files").await?;
    /// # Ok(()) }
    /// ```
    pub async fn connect_configured(&self, name: &str) -> Result<usize> {
        let mut servers = C::configured_servers(None).await?;
        let server = servers
            .remove(name)
            .with_context(|| format!("No configured MCP server '{name}'"))?;
        ensure!(server.enabled, "MCP server '{name}' is disabled");
        server.validate()?;
        self.connect_parts(
            name,
            &server.command,
            &server.args.iter().map(String::as_str).collect::<Vec<_>>(),
        )
        .await
    }
}
