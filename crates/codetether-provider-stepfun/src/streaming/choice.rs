//! Stream choice content and completion markers.
use crate::*;
pub(super) fn push(choice: &StreamChoice, chunks: &mut Vec<StreamChunk>) {
    if let Some(content) = &choice.delta.content {
        chunks.push(StreamChunk::Text(content.clone()));
    }

    super::tools::push(choice, chunks);
    if let Some(raw) = &choice.finish_reason {
        if let Some(reason) = codetether_provider_core::FinishReason::from_wire(raw) {
            chunks.push(StreamChunk::FinishReason(reason));
        }
        chunks.push(StreamChunk::Done { usage: None });
    }
}
