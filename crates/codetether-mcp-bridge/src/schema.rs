//! Bridge action and connection parameter schema.
use serde_json::{Value, json};
pub(super) fn parameters() -> Value {
    json!({
        "type": "object",
        "properties": {
            "action": {
                "type": "string",
                "description": "Discover configured servers or use external MCP tools/resources",
                "enum": ["list_servers", "list_tools", "call_tool", "list_resources", "read_resource"]
            },
            "server": {
                "type": "string",
                "description": "Saved name from [mcp.servers] in CodeTether TOML config, reloaded on each call. Use instead of command."
            },
            "command": {
                "type": "string",
                "description": "Explicit MCP subprocess command; use instead of server. Not needed for list_servers."
            },
            "tool_name": {
                "type": "string",
                "description": "Name of the MCP tool to call (required for call_tool)"
            },
            "arguments": {
                "type": "object",
                "description": "Arguments to pass to the MCP tool (for call_tool)"
            },
            "resource_uri": {
                "type": "string",
                "description": "URI of the resource to read (for read_resource)"
            }
        },
        "required": ["action"]
    })
}
