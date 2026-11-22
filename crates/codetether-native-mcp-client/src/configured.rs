//! Reload trusted MCP configuration at each named invocation.

use codetether_mcp_core::config::ServerConfig;
use std::{collections::BTreeMap, path::Path};

pub(crate) async fn load(
    workspace: Option<&Path>,
) -> anyhow::Result<BTreeMap<String, ServerConfig>> {
    let cwd = std::env::current_dir()?;
    let config = codetether_config::Config::load_for_workspace(workspace.unwrap_or(&cwd)).await?;
    for (name, server) in &config.mcp.servers {
        if name.trim().is_empty() {
            anyhow::bail!("MCP server names must not be blank");
        }
        server.validate()?;
    }
    Ok(config.mcp.servers)
}
