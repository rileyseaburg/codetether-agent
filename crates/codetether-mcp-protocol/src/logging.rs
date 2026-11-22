//! Log notifications sent by an MCP server.
//! Use [`LoggingMessageParams`] with a [`LogLevel`] severity.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Lowercase syslog-style severity levels.
/// # Examples
/// ```
/// use codetether_mcp_protocol::LogLevel;
/// match LogLevel::Info {
///     LogLevel::Info => assert_eq!(serde_json::to_value(LogLevel::Info).unwrap(), "info"),
///     _ => unreachable!(),
/// }
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    /// Diagnostic details.
    Debug,
    /// Informational message.
    Info,
    /// Notable normal condition.
    Notice,
    /// Warning condition.
    Warning,
    /// Error condition.
    Error,
    /// Critical condition.
    Critical,
    /// Immediate action needed.
    Alert,
    /// System unusable.
    Emergency,
}
/// Parameters of a log notification.
/// # Examples
/// ```
/// use codetether_mcp_protocol::{LoggingMessageParams, LogLevel};
/// let log = LoggingMessageParams { level: LogLevel::Info, logger: None, data: serde_json::json!("ready") };
/// assert!(log.logger.is_none());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingMessageParams {
    /// Severity.
    pub level: LogLevel,
    /// Optional logger name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logger: Option<String>,
    /// Arbitrary structured log payload.
    pub data: Value,
}
