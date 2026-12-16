//! Accumulated state for one transactional stream drain.

use codetether_provider_core::{ContentPart, Usage};
use codetether_stream_outcome::ToolAccumulator;
use std::collections::HashMap;

pub(super) struct DrainState {
    pub(super) text: String,
    pub(super) thinking: String,
    pub(super) reasoning_signature: Option<String>,
    pub(super) tools: Vec<ToolAccumulator>,
    pub(super) idx: HashMap<String, usize>,
    pub(super) usage: Usage,
    pub(super) finish_reason: Option<codetether_provider_core::FinishReason>,
    pub(super) completed: Vec<ContentPart>,
}

impl DrainState {
    pub(super) fn new() -> Self {
        Self {
            text: String::new(),
            thinking: String::new(),
            reasoning_signature: None,
            tools: Vec::new(),
            idx: HashMap::new(),
            usage: Usage::default(),
            finish_reason: None,
            completed: Vec::new(),
        }
    }

    pub(super) fn finish(
        self,
    ) -> (
        codetether_provider_core::CompletionResponse,
        Vec<ContentPart>,
    ) {
        let mut response = codetether_stream_outcome::build_response(
            self.thinking,
            self.reasoning_signature,
            self.text,
            self.tools,
            self.usage,
        );
        if let Some(reason) = self.finish_reason {
            response.finish_reason = reason;
        }
        (response, self.completed)
    }
}
