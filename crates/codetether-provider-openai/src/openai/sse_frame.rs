//! Map one parsed SSE frame to [`StreamChunk`]s for the raw reasoning stream.

use codetether_provider_core::StreamChunk;

#[path = "sse_progress.rs"]
mod progress;
use super::sse_tool::tool_chunks;
use super::sse_types::SseResponse;
pub(super) use super::sse_usage::to_usage;

/// Map a full SSE frame to chunks, recording whether output was produced.
pub(super) fn frame_chunks(
    parsed: &SseResponse,
    produced: &mut bool,
    ids: &mut std::collections::HashMap<usize, String>,
) -> Vec<StreamChunk> {
    let mut out: Vec<_> = parsed
        .prompt_progress
        .as_ref()
        .and_then(progress::parse)
        .into_iter()
        .collect();
    let Some(choice) = parsed.choices.first() else {
        return out;
    };
    if let Some(r) = &choice.delta.reasoning_content
        && !r.is_empty()
    {
        *produced = true;
        out.push(StreamChunk::Thinking(r.clone()));
    }
    if let Some(c) = &choice.delta.content
        && !c.is_empty()
    {
        *produced = true;
        out.push(StreamChunk::Text(c.clone()));
    }
    if let Some(tcs) = &choice.delta.tool_calls {
        for tc in tcs {
            let chunks = tool_chunks(tc, ids);
            *produced |= !chunks.is_empty();
            out.extend(chunks);
        }
    }
    if let Some(reason) = choice
        .finish_reason
        .as_deref()
        .and_then(codetether_provider_core::FinishReason::from_wire)
    {
        out.push(StreamChunk::FinishReason(reason));
    }
    out
}
