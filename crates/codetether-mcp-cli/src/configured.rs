//! Resolve saved MCP names without changing explicit subprocess behavior.

use anyhow::{Context, Result, ensure};
use codetether_cli_options::McpArgs;
use codetether_mcp_connections::ConnectionClient;
use std::path::Path;

pub(super) async fn resolve<C: ConnectionClient>(
    args: &McpArgs,
    explicit: Option<(String, Vec<String>)>,
    workspace: Option<&Path>,
) -> Result<Option<(String, Vec<String>)>> {
    let Some(name) = args.server_name.as_deref() else {
        return Ok(explicit);
    };
    ensure!(
        args.action != "serve",
        "--server-name selects an external client server, not serve"
    );
    ensure!(
        explicit.is_none(),
        "Use --server-name or an explicit command, not both"
    );
    let mut servers = C::configured_servers(workspace).await?;
    let server = servers
        .remove(name)
        .with_context(|| format!("No configured MCP server '{name}'"))?;
    ensure!(server.enabled, "MCP server '{name}' is disabled");
    server.validate()?;
    Ok(Some((server.command, server.args)))
}
