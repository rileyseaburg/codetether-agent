//! Saved configuration through the TUI's shared command dispatcher.
use super::Fixture;
use codetether_mcp_command::execute;

#[tokio::test]
#[ignore = "requires Node.js for the local stdio MCP fixture"]
async fn persistent_mcp_tui_connects_saved_name_and_reloads_on_reconnect() {
    let _lock = codetether_native_approval::test_env::lock_env();
    let fixture = Fixture::new();
    let global = codetether_config::Config::global_config_path().unwrap();
    std::fs::create_dir_all(global.parent().unwrap()).unwrap();
    let registry = crate::connections::TuiMcpRegistry::new();
    for value in ["first argument with spaces", "updated argument"] {
        fixture.write(value, true);
        std::fs::copy(fixture.root.join(".codetether/config.toml"), &global).unwrap();
        let definitions = execute(&registry, "configured").await;
        assert!(definitions.message.unwrap().contains("fixture"));
        let connected = execute(&registry, "connect fixture").await;
        assert!(connected.status.contains("1 tools"), "{}", connected.status);
        let listed = execute(&registry, "tools fixture").await;
        assert!(listed.message.unwrap().contains("echo"));
        let reply = registry
            .call_tool("fixture", "echo", serde_json::json!({}))
            .await
            .unwrap();
        assert!(reply.contains(value));
    }
    let bad = execute(&registry, "connect missing").await;
    assert!(bad.status.contains("No configured MCP server"));
}
