//! Real stdio framing against a fixture, through the native MCP tool runtime.
use super::Fixture;
use codetether_tool_core::Tool;
use serde_json::{Value, json};

#[tokio::test]
#[ignore = "requires Node.js for the local stdio MCP fixture"]
async fn persistent_mcp_runtime_reloads_edited_definitions() {
    let _lock = codetether_native_approval::test_env::lock_env();
    let fixture = Fixture::new();
    let tool = crate::mcp_bridge::McpBridgeTool::new();
    for value in ["first argument with spaces", "edited argument"] {
        fixture.write(value, true);
        let result = tool.execute(fixture.args("list_tools")).await.unwrap();
        assert!(result.success, "{}", result.output);
        assert!(result.output.contains("echo"));
        let mut args = fixture.args("call_tool");
        args["tool_name"] = json!("echo");
        args["arguments"] = json!({"value": 42});
        let result = tool.execute(args).await.unwrap();
        assert!(result.success, "{}", result.output);
        let output: Value = serde_json::from_str(&result.output).unwrap();
        assert_eq!(output["argv"], json!([value]));
        assert_eq!(output["input"]["value"], 42);
    }
    fixture.write("disabled", false);
    let denied = tool.execute(fixture.args("list_tools")).await.unwrap();
    assert!(!denied.success);
    assert!(denied.output.contains("disabled"));
    std::fs::remove_file(fixture.root.join(".codetether/config.toml")).unwrap();
    let missing = tool.execute(fixture.args("list_tools")).await.unwrap();
    assert!(!missing.success);
    assert!(missing.output.contains("No configured MCP server"));
}
