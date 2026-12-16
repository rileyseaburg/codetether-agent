//! JSON schema for Vault tool arguments.
use serde_json::{Value, json};

pub(crate) fn parameters() -> Value {
    json!({
        "type": "object",
        "properties": {
            "action": {
                "type": "string",
                "enum": ["status", "list", "inspect", "put"]
            },
            "provider": { "type": "string", "description": "Provider secret identifier" },
            "api_key": { "type": "string", "description": "Sensitive provider API key; never returned" },
            "base_url": { "type": "string" },
            "organization": { "type": "string" },
            "headers": { "type": "object", "additionalProperties": { "type": "string" } },
            "extra": { "type": "object", "description": "Provider-specific fields" }
        },
        "required": ["action"],
        "additionalProperties": false
    })
}
