use serde::{Deserialize, Serialize};

/// JSON-RPC request ID: either a string or a signed 64-bit integer, never null.
///
/// # Examples
///
/// ```
/// use codetether_mcp_protocol::RequestId;
/// let id = RequestId::from("job-1".to_owned());
/// match id {
///     RequestId::String(value) => assert_eq!(value, "job-1"),
///     RequestId::Number(_) => unreachable!(),
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum RequestId {
    /// Caller-supplied string identifier.
    String(String),
    /// Caller-supplied signed integer identifier.
    Number(i64),
}

impl From<i64> for RequestId {
    fn from(n: i64) -> Self {
        RequestId::Number(n)
    }
}
impl From<String> for RequestId {
    fn from(s: String) -> Self {
        RequestId::String(s)
    }
}
