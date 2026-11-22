//! Persistent named MCP definitions shared by global and trusted project config.

pub use codetether_mcp_core::config::ServerConfig;
use serde::{Deserialize, Deserializer, Serialize, de::Error};
use std::collections::BTreeMap;

/// MCP subprocess definitions indexed by their user-assigned names.
///
/// Definitions are replaced as whole entries during merge, not merged field by
/// field. Untrusted project overlays cannot change global MCP definitions.
///
/// # Examples
/// ```
/// use codetether_config::McpConfig;
/// let config = McpConfig::default();
/// assert!(config.servers.is_empty());
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct McpConfig {
    /// Named server definitions. Omitted configuration leaves the map empty.
    #[serde(default, deserialize_with = "servers")]
    pub servers: BTreeMap<String, ServerConfig>,
}

fn servers<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, ServerConfig>, D::Error> {
    let servers = BTreeMap::<String, ServerConfig>::deserialize(deserializer)?;
    for (name, server) in &servers {
        server
            .validate()
            .map_err(|error| D::Error::custom(format!("MCP server {name:?}: {error}")))?;
    }
    Ok(servers)
}
