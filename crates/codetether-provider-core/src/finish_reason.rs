use serde::{Deserialize, Serialize};

/// Why generation stopped: natural stop, length limit, tool calls, filtering or error.
///
/// # Examples
///
/// ```rust
/// use codetether_provider_core::FinishReason;
/// match FinishReason::Stop {
///     FinishReason::Stop => assert_eq!(serde_json::to_string(&FinishReason::Stop).unwrap(), "\"stop\""),
///     _ => panic!("expected natural stop"),
/// }
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    /// Natural stop or stop sequence hit.
    Stop,
    /// Hit the `max_tokens` limit.
    Length,
    /// The model requested tool execution.
    ToolCalls,
    /// Content was filtered by safety systems.
    ContentFilter,
    /// An error occurred.
    Error,
}

/// Shared normalization for providers that send a textual stop reason.
impl FinishReason {
    /// Recognize an explicit stop reason while preserving the caller's fallback
    /// for absent or unrecognized provider values.
    /// # Arguments
    /// * `reason` — Stop reason from a response or a streaming choice.
    /// # Returns
    /// A normalized reason if the value is recognized.
    /// # Examples
    /// ```
    /// use codetether_provider_core::FinishReason;
    /// assert_eq!(FinishReason::from_wire("max_tokens"), Some(FinishReason::Length));
    /// ```
    pub fn from_wire(reason: &str) -> Option<Self> {
        match reason {
            "length" | "max_tokens" | "max_output_tokens" | "MAX_TOKENS" => Some(Self::Length),
            "tool_calls" | "function_call" | "tool_use" => Some(Self::ToolCalls),
            "sensitive" | "content_filter" => Some(Self::ContentFilter),
            "error" => Some(Self::Error),
            "stop" | "end_turn" | "stop_sequence" | "STOP" => Some(Self::Stop),
            _ => None,
        }
    }
}
