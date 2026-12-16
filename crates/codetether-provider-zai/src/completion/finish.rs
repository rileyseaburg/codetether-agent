//! Normalize provider stop reasons across buffered and streaming responses.
use crate::FinishReason;

pub(crate) fn finish(reason: Option<&str>, has_tool_calls: bool) -> FinishReason {
    match reason.and_then(FinishReason::from_wire) {
        None | Some(FinishReason::Stop) if has_tool_calls => FinishReason::ToolCalls,
        other => other.unwrap_or(FinishReason::Stop),
    }
}
