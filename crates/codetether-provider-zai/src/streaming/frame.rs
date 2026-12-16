//! Parse SSE data frames. A lost frame could change an executable argument.
use crate::{StreamChunk, streaming::state::State, zai_stream_types::ZaiStreamResponse};

pub(crate) fn process(
    state: &mut State,
    line: &str,
    chunks: &mut Vec<StreamChunk>,
    text_buf: &mut String,
) {
    let Some(data) = line.strip_prefix("data:").map(str::trim) else {
        return;
    };
    if data == "[DONE]" {
        state.finish(chunks, text_buf);
        return;
    }
    if data.is_empty() {
        return;
    }
    state.frames += 1;
    let parsed = match serde_json::from_str::<ZaiStreamResponse>(data) {
        Ok(frame) if frame.error.is_none() => frame,
        result => {
            state.terminated = true;
            let frame = state.frames;
            let kind = match result {
                Ok(_) => format!("provider error in frame {frame}"),
                Err(error) => format!(
                    "SSE decode failure in frame {frame} ({:?}, column {}, {} bytes)",
                    error.classify(),
                    error.column(),
                    data.len()
                ),
            };
            chunks.push(StreamChunk::Error(format!("zai-permanent: Z.AI {kind}")));
            return;
        }
    };
    if let Some(usage) = parsed.usage.as_ref() {
        state.final_usage = Some(if state.total_prompt_usage {
            super::usage::total_prompt(usage)
        } else {
            crate::usage::convert(usage)
        });
    }
    if let Some(choice) = parsed.choices.first() {
        super::choice::process(state, choice, chunks, text_buf);
    }
}
