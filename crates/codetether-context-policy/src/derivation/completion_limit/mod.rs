// Session completion output-token configuration.

use codetether_provider_core::limits::context_window_for_model;

const PROTOCOL_OVERHEAD_TOKENS: usize = 2_048;

/// Returns the configured positive output-token limit, defaulting to 8192.
///
/// # Examples
///
/// ```rust
/// let limit = codetether_context_policy::derivation::completion_limit::session_completion_max_tokens();
/// assert!(limit > 0);
/// ```
pub fn session_completion_max_tokens() -> usize {
    std::env::var("CODETETHER_SESSION_MAX_TOKENS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(8192)
}

/// Clamp a configured output-token limit so it cannot exhaust a smaller model's
/// context window.
///
/// Values up to half of `window` are preserved verbatim. If `configured` alone
/// exceeds `window - 2048` (for example `CODETETHER_SESSION_MAX_TOKENS=64000`
/// set for large cloud models while switching to a 32k local model), the limit
/// falls back to `window / 4` so input context and output generation both keep
/// usable headroom.
///
/// # Examples
///
/// ```rust
/// use codetether_context_policy::derivation::completion_limit::cap_for_window;
///
/// assert_eq!(cap_for_window(64_000, 200_000), 64_000);
/// assert_eq!(cap_for_window(64_000, 32_768), 8_192);
/// assert_eq!(cap_for_window(16_000, 32_768), 16_000);
/// ```
pub fn cap_for_window(configured: usize, window: usize) -> usize {
    let half = (window / 2).max(1);
    if configured <= half {
        configured
    } else if configured >= window.saturating_sub(PROTOCOL_OVERHEAD_TOKENS) {
        (window / 4).max(1)
    } else {
        half
    }
}

/// Returns [`session_completion_max_tokens`] bounded to the context window of `model`.
///
/// # Examples
///
/// ```rust
/// let limit = codetether_context_policy::derivation::completion_limit::session_completion_max_tokens_for_model("qwen4/qwen4-35b");
/// assert!(limit > 0 && limit <= 16_384);
/// ```
pub fn session_completion_max_tokens_for_model(model: &str) -> usize {
    cap_for_window(
        session_completion_max_tokens(),
        context_window_for_model(model),
    )
}
