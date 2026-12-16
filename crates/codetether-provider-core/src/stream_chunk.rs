//! Provider-neutral streaming events.

use super::{ContentPart, Usage};

/// A streaming chunk produced by streaming provider implementations.
///
/// # Examples
///
/// ```rust
/// use codetether_provider_core::StreamChunk;
/// let chunk = StreamChunk::Text("hello".into());
/// assert!(matches!(chunk, StreamChunk::Text(_)));
/// ```
#[derive(Debug, Clone)]
pub enum StreamChunk {
    /// Transport activity without model output.
    KeepAlive,
    /// Input tokens processed so far, including cached tokens. This is not generated output.
    PromptProgress { processed: usize, total: usize },
    /// Incremental text delta.
    Text(String),
    /// Model thinking/reasoning content.
    Thinking(String),
    /// Beginning of a tool call.
    ToolCallStart { id: String, name: String },
    /// Partial tool-call arguments.
    ToolCallDelta { id: String, arguments_delta: String },
    /// End of a tool call.
    ToolCallEnd { id: String },
    /// One complete Responses output item that can survive a later disconnect.
    OutputItemDone { content: ContentPart },
    /// Provider-reported generation stop. Usage and [Self::Done] may follow.
    FinishReason(super::FinishReason),
    /// Stream finished.
    Done { usage: Option<Usage> },
    /// Terminal stream error.
    Error(String),
}
