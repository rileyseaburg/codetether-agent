//! Resolve one explicit subprocess or freshly loaded persistent server.

use crate::Host;
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

pub(super) async fn command<H: Host>(args: &Value) -> Result<(String, Vec<String>)> {
    match (args.get("server"), args.get("command")) {
        (Some(_), Some(_)) => bail!("Use either 'server' or 'command', not both"),
        (Some(server), None) => {
            let name = server.as_str().context("'server' must be a string")?;
            let mut servers = H::configured_servers(args).await?;
            let config = servers
                .remove(name)
                .with_context(|| format!("No configured MCP server '{name}'"))?;
            ensure!(config.enabled, "MCP server '{name}' is disabled");
            config.validate()?;
            Ok((config.command, config.args))
        }
        (None, Some(command)) => {
            let text = command.as_str().context("'command' must be a string")?;
            let mut parts = text.split_whitespace().map(str::to_owned);
            let command = parts.next().context("Empty command")?;
            Ok((command, parts.collect()))
        }
        (None, None) => bail!("Provide a configured 'server' or explicit 'command'"),
    }
}

pub(super) async fn list<H: Host>(args: &Value) -> Result<codetether_tool_core::ToolResult> {
    let servers = H::configured_servers(args).await?;
    Ok(codetether_tool_core::ToolResult::success(
        serde_json::to_string_pretty(&servers)?,
    ))
}
