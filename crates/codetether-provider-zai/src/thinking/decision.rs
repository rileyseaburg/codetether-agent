//! Decision helpers for Z.AI thinking modes and historical reasoning replay.
use super::instruction::contains_explicit_short_answer_instruction;
use crate::{CompletionRequest, ContentPart, Role};

/// Return whether a Z.AI model uses forced thinking that cannot be disabled.
///
/// Per Z.AI documentation, GLM-5.4, GLM-5.3, and GLM-5.3-Flash always run with
/// thinking enabled and do not allow `"thinking": {"type": "disabled"}`.
///
/// # Arguments
/// * `model` - Model identifier, with or without a provider prefix.
///
/// # Returns
/// `true` for GLM-5.4, GLM-5.3, and GLM-5.3-Flash models; `false` otherwise.
///
/// # Examples
///
/// ```
/// use codetether_provider_zai::thinking::model_requires_thinking;
///
/// assert!(model_requires_thinking("glm-5.4"));
/// assert!(model_requires_thinking("zai/glm-5.3-flash"));
/// assert!(!model_requires_thinking("glm-5.2"));
/// ```
pub fn model_requires_thinking(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();
    lower.contains("glm-5.4") || lower.contains("glm-5.3")
}

/// Decide whether a request should disable thinking for this turn.
///
/// Always returns `false` for forced-thinking models (`glm-5.4`, `glm-5.3`,
/// `glm-5.3-flash`). For turn-level-capable models (`glm-5.2`, `glm-5.1`,
/// `glm-5`, `glm-4.7`), disables thinking on explicit short-answer prompts or
/// short inputs with `max_tokens <= 256`.
///
/// # Arguments
/// * `request` - Model, conversation messages, and output-token limit.
///
/// # Returns
/// `true` when turn-level thinking can and should be disabled; `false` otherwise.
///
/// # Examples
///
///     use codetether_provider_zai::{CompletionRequest, thinking};
///     fn decision(request: &CompletionRequest) -> bool {
///         thinking::should_disable_thinking_for_request(request)
///     }
pub fn should_disable_thinking_for_request(request: &CompletionRequest) -> bool {
    if model_requires_thinking(&request.model) {
        return false;
    }
    let Some(user) = request.messages.iter().rev().find(|m| m.role == Role::User) else {
        return false;
    };
    if contains_explicit_short_answer_instruction(user) {
        return true;
    }
    let length: usize = user
        .content
        .iter()
        .map(|part| match part {
            ContentPart::Text { text } => text.chars().count(),
            _ => 0,
        })
        .sum();
    request.max_tokens.is_some_and(|max| max <= 256) && (1..=512).contains(&length)
}

/// Decide whether unmodified historical `reasoning_content` should be replayed.
///
/// Preserved and interleaved thinking require sending unmodified historical
/// `reasoning_content` blocks whenever thinking is enabled for the request.
///
/// # Arguments
/// * `request` - Completion request whose model and turn policy are checked.
///
/// # Returns
/// `true` when historical `reasoning_content` should be included on assistant
/// turns; `false` when thinking is disabled for this turn.
///
/// # Examples
///
///     use codetether_provider_zai::{CompletionRequest, thinking};
///     fn preserve(request: &CompletionRequest) -> bool {
///         thinking::should_preserve_reasoning_for_request(request)
///     }
pub fn should_preserve_reasoning_for_request(request: &CompletionRequest) -> bool {
    !should_disable_thinking_for_request(request)
}
