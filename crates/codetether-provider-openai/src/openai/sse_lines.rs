//! Line-buffer draining for the raw reasoning SSE stream.

use codetether_provider_core::{StreamChunk, Usage};

use super::sse_frame::{frame_chunks, to_usage};
use super::sse_types::SseResponse;

/// Consume complete lines from `buffer`, appending chunks to `out`.
pub(super) fn drain_lines(
    buffer: &mut Vec<u8>,
    produced: &mut bool,
    usage: &mut Option<Usage>,
    ids: &mut std::collections::HashMap<usize, String>,
    out: &mut Vec<StreamChunk>,
) {
    while let Some(end) = buffer.iter().position(|&b| b == b'\n') {
        let bytes: Vec<_> = buffer.drain(..=end).collect();
        let Ok(line) = std::str::from_utf8(&bytes).map(str::trim) else {
            out.push(StreamChunk::Error("Invalid UTF-8 in SSE frame".into()));
            return;
        };
        let Some(data) = line.strip_prefix("data:").map(str::trim_start) else {
            continue;
        };
        if data == "[DONE]" {
            if !*produced {
                out.push(StreamChunk::Error(
                    "stream ended without producing any content (empty response)".to_string(),
                ));
            }
            out.push(StreamChunk::Done {
                usage: usage.take(),
            });
            continue;
        }
        let Ok(parsed) = serde_json::from_str::<SseResponse>(data) else {
            out.push(StreamChunk::Error("Invalid JSON in chat SSE frame".into()));
            return;
        };
        let reported_usage = parsed.usage.as_ref().or_else(|| {
            parsed
                .x_groq
                .as_ref()
                .and_then(|metadata| metadata.usage.as_ref())
        });
        if let Some(u) = reported_usage {
            *usage = Some(to_usage(u));
        }
        out.extend(frame_chunks(&parsed, produced, ids));
    }
}
