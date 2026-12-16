//! Buffer SSE bytes until UTF-8 characters and lines are complete.
use crate::{StreamChunk, streaming::state::State};

pub(crate) fn append(state: &mut State, bytes: &[u8]) -> Vec<StreamChunk> {
    crate::capture::record_bytes(bytes);
    let mut chunks = Vec::new();
    let mut text_buf = String::new();
    for part in bytes.split_inclusive(|byte| *byte == b'\n') {
        if state.terminated {
            break;
        }
        state.buffer.extend_from_slice(part);
        if !part.ends_with(b"\n") {
            continue;
        }
        let mut line = std::mem::take(&mut state.buffer);
        let Ok(text) = std::str::from_utf8(&line) else {
            state.terminated = true;
            chunks.push(StreamChunk::Error(format!(
                "zai-permanent: invalid UTF-8 in Z.AI SSE after {} frames",
                state.frames
            )));
            break;
        };
        super::frame::process(state, text.trim(), &mut chunks, &mut text_buf);
        line.clear();
        state.buffer = line;
    }
    if !text_buf.is_empty() && !state.terminated {
        chunks.push(StreamChunk::Text(text_buf));
    }
    chunks
}
