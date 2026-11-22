//! MCP serialization retains literal process arguments and defaults.
use crate::{Config, ServerConfig};

#[test]
fn mcp_roundtrip_preserves_spaces_and_disabled_state() {
    let config: Config = toml::from_str(
        r#"
[mcp.servers.files]
command = "/path with spaces/server"
args = ["argument with spaces", "", "--flag"]
enabled = false
"#,
    )
    .unwrap();
    let server = &config.mcp.servers["files"];
    assert_eq!(server.args, ["argument with spaces", "", "--flag"]);
    assert!(!server.enabled);
    let restored: Config = toml::from_str(&toml::to_string(&config).unwrap()).unwrap();
    assert_eq!(restored.mcp, config.mcp);
}

#[test]
fn mcp_defaults_are_empty_and_servers_enabled() {
    let empty: Config = toml::from_str("").unwrap();
    assert!(empty.mcp.servers.is_empty());
    let server: ServerConfig = toml::from_str("command = 'server'").unwrap();
    assert!(server.enabled);
    assert!(server.args.is_empty());
    assert!(server.validate().is_ok());
}
