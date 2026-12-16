//! State retained between chunks of a single SSE response.
use crate::{StreamChunk, Usage, stream_output::OutputSeen, zai_stream_state::ZaiStreamToolState};
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct State {
    pub(crate) total_prompt_usage: bool,
    pub(crate) buffer: Vec<u8>,
    pub(crate) terminated: bool,
    pub(crate) reasoning_bytes: usize,
    pub(crate) tool_states: HashMap<usize, ZaiStreamToolState>,
    pub(crate) next_tool_index: usize,
    pub(crate) last_tool_index: Option<usize>,
    pub(crate) seen: OutputSeen,
    pub(crate) frames: usize,
    pub(crate) last_finish: Option<String>,
    pub(crate) final_usage: Option<Usage>,
}
impl State {
    pub(super) fn finish(&mut self, chunks: &mut Vec<StreamChunk>, text_buf: &mut String) {
        self.terminated = true;
        tracing::info!(
            finish_reason = self.last_finish.as_deref().unwrap_or("missing"),
            frames = self.frames,
            reasoning_bytes = self.reasoning_bytes,
            calls = self.tool_states.len(),
            "Z.AI stream finished"
        );
        crate::stream_done::finish(
            chunks,
            text_buf,
            &mut self.seen,
            &mut self.tool_states,
            self.frames,
            self.last_finish.as_deref(),
            self.final_usage.take(),
        );
    }
}
