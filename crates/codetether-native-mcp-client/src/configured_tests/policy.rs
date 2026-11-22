//! Named definitions still require authorization and preserve argv identity.
use super::Fixture;
use codetether_config::{AccessMode, Config};
use codetether_tool_core::Tool;
use serde_json::json;

#[tokio::test]
async fn persistent_mcp_discovery_does_not_spawn_and_calls_require_approval() {
    let _lock = codetether_native_approval::test_env::lock_env();
    let fixture = Fixture::new();
    fixture.write("argument with spaces", true);
    Config::apply_process_access_mode_override(Some(AccessMode::Ask));
    let tool = crate::mcp_bridge::McpBridgeTool::new();
    let listed = tool.execute(fixture.args("list_servers")).await.unwrap();
    assert!(listed.success);
    assert!(listed.output.contains("fixture"));
    let denied = tool.execute(fixture.args("list_tools")).await.unwrap();
    assert!(
        !denied.success,
        "named server must not bypass ask-mode approval"
    );
    let mut ambiguous = fixture.args("list_tools");
    ambiguous["command"] = json!("untrusted-command");
    assert!(!tool.execute(ambiguous).await.unwrap().success);
}

#[test]
fn persistent_mcp_approval_identity_preserves_argument_boundaries() {
    let one = codetether_mcp_bridge::policy::policy_args("node", &["a b"], None);
    let two = codetether_mcp_bridge::policy::policy_args("node", &["a", "b"], None);
    assert_ne!(one, two);
    assert_eq!(
        one,
        codetether_mcp_approval::subprocess::policy_args("node", &["a b"], None)
    );
    assert_eq!(one["argv"], json!(["a b"]));
    let exe = codetether_mcp_bridge::policy::policy_args("node a", &["b"], None);
    assert_ne!(exe, two);
}
