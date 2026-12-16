//! Counters, guards and output retained during one prompt turn.

/// Progress counters retained across prompt-loop steps.
/// # Examples
/// ```
/// let state = codetether_prompt_loop::LoopState::new(Some(5));
/// assert_eq!(state.max_steps, Some(5));
/// assert!(state.output.is_empty());
/// ```
pub struct LoopState {
    /// Assistant text accumulated for the final result.
    pub output: String,
    /// Optional maximum provider/tool iterations allowed for the turn.
    pub max_steps: Option<usize>,
    pub(crate) build: Option<crate::response::BuildEvidence>,
    pub(crate) stagnant_steps: u32,
    pub(crate) tracked_files: usize,
    pub(crate) shorter_requested: bool,
    pub(crate) human_epoch: u64,
    /// Number of failed post-edit validation attempts.
    pub validation_retries: u8,
    /// Exact tool invocations declined by the user during this turn.
    pub decline_guard: codetether_runtime_policy::decline::DeclineGuard,
    /// Consecutive code-search calls returning no matches.
    pub codesearch_misses: u32,
    /// Build-mode retries waiting for an execution tool call.
    pub build_retries: u8,
    /// Retries after prose promised but omitted a native tool call.
    pub native_retries: u8,
    /// Consecutive completions with hidden reasoning and no visible text or calls.
    pub(crate) thinking_only_turns: u8,
    pub(crate) thinking_lengths: Option<(String, String, u8)>,
    /// Output budget on the last dispatched completion request.
    pub(crate) max_tokens: Option<usize>,
    /// Tool invocations during this run, excluding rejected and malformed calls.
    pub tools_executed: usize,
    /// Correlation identifier used for agent-bus messages.
    pub turn_id: String,
    /// Baseline for durable goal elapsed-time accounting.
    pub goal_accounted_at: std::time::Instant,
    /// Diagnostic signature of the latest exhausted goal failure.
    pub goal_failure_signature: Option<String>,
    /// Consecutive failed goal turns across all provider error categories.
    pub goal_failure_repeats: u8,
}
