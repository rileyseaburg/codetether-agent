//! Parse bridge commands, authorize them and dispatch a single action.
use crate::Host;
use anyhow::Result;
use codetether_tool_core::ToolResult;
use serde_json::Value;
pub(super) async fn run<H: Host>(args: Value) -> Result<ToolResult> {
    let action = args["action"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("Missing 'action' parameter"))?;
    if action == "list_servers" {
        return super::resolve::list::<H>(&args).await;
    }
    if !matches!(
        action,
        "list_tools" | "call_tool" | "list_resources" | "read_resource"
    ) {
        return Ok(ToolResult::error(format!("Unknown action: {action}")));
    }
    let (command, arguments) = match super::resolve::command::<H>(&args).await {
        Ok(command) => command,
        Err(error) => return Ok(ToolResult::error(error.to_string())),
    };
    let cmd = command.as_str();
    let cmd_args: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let approval_id = args["approval_id"].as_str();
    if let Some(blocked) = super::policy::blocked::<H>(cmd, &cmd_args, approval_id).await {
        return Ok(blocked);
    }

    match action {
        "list_tools" => super::list_tools::run::<H>(cmd, &cmd_args, approval_id).await,
        "call_tool" => super::call_tool::run::<H>(cmd, &cmd_args, approval_id, &args).await,
        "list_resources" => super::list_resources::run::<H>(cmd, &cmd_args, approval_id).await,
        "read_resource" => super::read_resource::run::<H>(cmd, &cmd_args, approval_id, &args).await,
        _ => Ok(ToolResult::error(format!("Unknown action: {}", action))),
    }
}
