//! Connect a named server, replacing an existing client with the same name.
use super::{ConnectionClient, Connections};
use anyhow::{Result, anyhow};
impl<C: ConnectionClient> Connections<C> {
    /// Connect a named server, replacing an existing client with the same name.
    /// # Errors
    /// Returns the existing client error or a missing-server/invalid-command error.
    /// # Arguments
    /// * `name` - Registry key.
    /// * `command` - Whitespace-separated subprocess command and arguments.
    /// # Returns
    /// Current tool count of the connected server.
    /// # Examples
    /// ```no_run
    /// # async fn example<C: codetether_mcp_connections::ConnectionClient>(registry: &codetether_mcp_connections::Connections<C>) -> anyhow::Result<()> {
    /// let _ = registry.connect("files", "files-server").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn connect(&self, name: &str, command: &str) -> Result<usize> {
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            return Err(anyhow!("Empty MCP command"));
        }

        self.connect_parts(name, parts[0], &parts[1..]).await
    }
}
