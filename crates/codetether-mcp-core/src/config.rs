//! Shared persistent MCP subprocess configuration.
//!
//! [`ServerConfig`] preserves argument boundaries. Call [`ServerConfig::validate`]
//! before using a definition; launch authorization remains the caller's job.

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

/// One MCP subprocess definition, without shell parsing or credentials.
///
/// # Examples
/// ```
/// use codetether_mcp_core::config::ServerConfig;
/// let server = ServerConfig {
///     command: "node".into(),
///     args: vec!["/path with spaces/server.js".into()],
///     enabled: true,
/// };
/// assert!(server.validate().is_ok());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
    /// Executable path or name, passed directly to the process launcher.
    pub command: String,
    /// Literal argument vector; spaces inside entries are preserved.
    #[serde(default)]
    pub args: Vec<String>,
    /// Whether callers may connect this server (defaults to true).
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
}

fn enabled_by_default() -> bool {
    true
}

impl ServerConfig {
    /// Check the executable and arguments without launching a subprocess.
    /// # Arguments
    /// * `self` — Definition to validate, including disabled definitions.
    /// # Returns
    /// `Ok(())` for a nonblank command and NUL-free command/arguments.
    /// # Errors
    /// Rejects blank commands and embedded NUL bytes. Does not check executable
    /// existence, grant trust, or authorize a subprocess launch.
    /// # Examples
    /// ```
    /// use codetether_mcp_core::config::ServerConfig;
    /// let server = ServerConfig { command: " ".into(), args: vec![], enabled: true };
    /// assert!(server.validate().is_err());
    /// ```
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.command.trim().is_empty(),
            "MCP command must not be blank"
        );
        ensure!(
            !self.command.contains('\0'),
            "MCP command must not contain NUL"
        );
        ensure!(
            self.args.iter().all(|arg| !arg.contains('\0')),
            "MCP arguments must not contain NUL"
        );
        Ok(())
    }
}
