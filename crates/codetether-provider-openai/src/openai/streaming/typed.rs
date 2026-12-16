//! Preserve call identities and the explicit completion boundary across SDK chunks.
use super::*;
use std::collections::HashMap;

pub(super) fn typed_response_chunks(
    response: async_openai::types::chat::CreateChatCompletionStreamResponse,
    ids: &mut HashMap<u32, String>,
) -> Vec<StreamChunk> {
    let mut out = Vec::new();
    let Some(choice) = response.choices.into_iter().next() else {
        return out;
    };
    if let Some(content) = choice.delta.content.filter(|s| !s.is_empty()) {
        out.push(StreamChunk::Text(content));
    }
    for tc in choice.delta.tool_calls.into_iter().flatten() {
        let Some(func) = tc.function else { continue };
        let id = ids.entry(tc.index).or_insert_with(|| {
            let id = tc.id.unwrap_or_else(|| format!("tool_{}", tc.index));
            out.push(StreamChunk::ToolCallStart {
                id: id.clone(),
                name: func.name.unwrap_or_default(),
            });
            id
        });
        if let Some(args) = func.arguments.filter(|s| !s.is_empty()) {
            out.push(StreamChunk::ToolCallDelta {
                id: id.clone(),
                arguments_delta: args,
            });
        }
    }
    if let Some(finish) = choice.finish_reason {
        let reason = match finish {
            OpenAIFinishReason::Length => FinishReason::Length,
            OpenAIFinishReason::ContentFilter => FinishReason::ContentFilter,
            OpenAIFinishReason::ToolCalls => FinishReason::ToolCalls,
            _ => FinishReason::Stop,
        };
        out.push(StreamChunk::FinishReason(reason));
        let usage = response.usage.map(|u| Usage {
            prompt_tokens: u.prompt_tokens as usize,
            completion_tokens: u.completion_tokens as usize,
            total_tokens: u.total_tokens as usize,
            ..Default::default()
        });
        out.push(StreamChunk::Done { usage });
    }
    out
}
