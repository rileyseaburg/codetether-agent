//! The finish reason can precede a separate usage event and the final marker.
use super::parse::State;
use anyhow::{Result, ensure};
use codetether_provider_core::{FinishReason, StreamChunk};

impl State {
    pub fn stop(&mut self, reason: &str, out: &mut Vec<StreamChunk>) -> Result<()> {
        let reason = FinishReason::from_wire(reason)
            .ok_or_else(|| anyhow::anyhow!("Unexpected DeepSeek finish reason: {reason}"))?;
        ensure!(
            reason != FinishReason::Error,
            "DeepSeek reported a generation error"
        );
        ensure!(
            reason != FinishReason::ToolCalls || !self.ids.is_empty(),
            "Missing DeepSeek tool calls"
        );
        ensure!(
            self.ids.is_empty() || reason == FinishReason::ToolCalls,
            "Incomplete DeepSeek tool calls"
        );
        for id in self.ids.values() {
            out.push(StreamChunk::ToolCallEnd { id: id.clone() });
        }
        out.push(StreamChunk::FinishReason(reason));
        self.reason = Some(reason);
        Ok(())
    }

    pub fn finish(self) -> StreamChunk {
        if self.reason.is_none() {
            StreamChunk::Error("DeepSeek stream closed without a finish reason".into())
        } else if !self.produced {
            StreamChunk::Error("DeepSeek stream ended without producing any content".into())
        } else {
            StreamChunk::Done { usage: self.usage }
        }
    }
}
