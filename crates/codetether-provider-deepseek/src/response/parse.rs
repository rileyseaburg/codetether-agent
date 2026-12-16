//! Convert each complete SSE event immediately, retaining only per-call IDs and usage.
use super::envelope::Frame;
use anyhow::{Result, bail, ensure};
use codetether_provider_core::{FinishReason, StreamChunk, Usage};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct State {
    pub ids: HashMap<usize, String>,
    pub usage: Option<Usage>,
    pub reason: Option<FinishReason>,
    pub produced: bool,
}

impl State {
    pub fn parse(&mut self, data: &str) -> Result<Vec<StreamChunk>> {
        let frame: Frame = serde_json::from_str(data)
            .map_err(|err| anyhow::anyhow!("Invalid DeepSeek frame at column {}", err.column()))?;
        if let Some(error) = frame.error {
            bail!("DeepSeek API error: {error}");
        }
        if let Some(usage) = frame.usage {
            self.usage = Some(usage.into());
        }
        let mut out = Vec::new();
        let Some(choice) = frame.choices.into_iter().next() else {
            ensure!(self.usage.is_some(), "Empty DeepSeek frame");
            return Ok(out);
        };
        ensure!(
            self.reason.is_none(),
            "DeepSeek sent output after the finish reason"
        );
        let delta = choice.delta;
        if let Some(text) = delta.reasoning_content.filter(|s| !s.is_empty()) {
            out.push(StreamChunk::Thinking(text));
        }
        if let Some(text) = delta.content.filter(|s| !s.is_empty()) {
            out.push(StreamChunk::Text(text));
        }
        for call in delta.tool_calls.into_iter().flatten() {
            call.append(&mut self.ids, &mut out)?;
        }
        self.produced |= !out.is_empty();
        if let Some(reason) = choice.finish_reason {
            self.stop(&reason, &mut out)?;
        }
        Ok(out)
    }
}
