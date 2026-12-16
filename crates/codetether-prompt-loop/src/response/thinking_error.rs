//! Terminal failure for repeated hidden-only completions.
use codetether_provider_core::FinishReason;

/// The provider exhausted the prompt turn's hidden-reasoning retries.
///
/// # Examples
/// ```
/// use codetether_prompt_loop::response::ThinkingOnlyExhausted;
/// use codetether_provider_core::FinishReason;
/// let failure = ThinkingOnlyExhausted {
///     provider: "zai".into(), model: "glm-5.4".into(), turns: 3,
///     finish_reason: FinishReason::Length, completion_tokens: 2000,
///     max_tokens: Some(2000), tools_executed: 0, files_touched: 0,
/// };
/// assert!(failure.to_string().contains("3 consecutive"));
/// ```
#[derive(Debug, thiserror::Error)]
#[error(
    "{provider}/{model} returned only reasoning for {turns} consecutive responses. Recovery exhausted (finish_reason={finish_reason:?}, completion_tokens={completion_tokens}, max_tokens={limit}). Tools executed: {tools_executed}. Files touched by tracked edits: {files_touched}.",
    limit = .max_tokens.map_or_else(|| "unset".into(), |n| n.to_string())
)]
pub struct ThinkingOnlyExhausted {
    /// Active provider and model at exhaustion.
    pub provider: String,
    /// Model identifier from the active request.
    pub model: String,
    /// Number of consecutive hidden-only completions.
    pub turns: u8,
    /// Final completion's normalized stop reason.
    pub finish_reason: FinishReason,
    /// Final completion's reported output tokens, zero if unavailable.
    pub completion_tokens: usize,
    /// Requested output limit when set.
    pub max_tokens: Option<usize>,
    /// Invocations across the run, including parallel reads.
    pub tools_executed: usize,
    /// Distinct paths recorded by successful edit tools, excluding unrelated changes.
    pub files_touched: usize,
}
