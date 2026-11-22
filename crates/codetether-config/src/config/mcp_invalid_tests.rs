//! MCP rejects malformed subprocess definitions and misspelled fields.
use crate::{Config, ServerConfig};
use serde_json::json;

#[test]
fn mcp_invalid_commands_and_arguments_are_rejected() {
    for (command, args) in [
        ("", vec![]),
        ("  ", vec![]),
        ("bad\0command", vec![]),
        ("server", vec!["bad\0arg"]),
    ] {
        let wire = json!({"command": command, "args": args, "enabled": false});
        let server: ServerConfig = serde_json::from_value(wire.clone()).unwrap();
        assert!(server.validate().is_err());
        assert!(
            serde_json::from_value::<Config>(json!({
                "mcp": {"servers": {"bad": wire}}
            }))
            .is_err()
        );
    }
}

#[test]
fn mcp_unknown_fields_and_wrong_argument_types_are_rejected() {
    for wire in [
        json!({"command":"server", "argz":[]}),
        json!({"command":"server", "args":"not-an-array"}),
        json!({"command":"server", "enabled":"false"}),
        json!({"args":[]}),
    ] {
        assert!(serde_json::from_value::<ServerConfig>(wire.clone()).is_err());
        assert!(
            serde_json::from_value::<Config>(json!({
                "mcp":{"servers":{"bad":wire}}
            }))
            .is_err()
        );
    }
    assert!(toml::from_str::<Config>("[mcp]\nserverz = {}").is_err());
}
