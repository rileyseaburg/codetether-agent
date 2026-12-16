//! Apply provider limits before reserving space for input and optional context.
use super::{cap_for_window, positive_setting, session_completion_max_tokens};
use codetether_provider_core::limits::context_window_for_model;

const GLM_DEFAULT: usize = 16_384;
const GLM_RETRY_CEILING: usize = 65_536;

/// Choose the output reservation for a session request.
///
/// # Arguments
/// * `provider` — Active provider, or an empty string for a bare model ID.
/// * `model` — Bare or provider-qualified ID used for context-window lookup.
/// * `length_retries` — Consecutive reasoning-only responses stopped by length.
///
/// # Returns
/// The window-bounded limit. GLM-5.4 uses at least 16,384 tokens unless
/// `CODETETHER_GLM_5_4_MAX_TOKENS` pins the limit, including on retries.
///
/// # Examples
/// ```
/// use codetether_context_policy::derivation::completion_limit::for_target;
/// assert!(for_target("zai", "glm-5.4", 0) > 0);
/// ```
pub fn for_target(provider: &str, model: &str, length_retries: u8) -> usize {
    let session = session_completion_max_tokens();
    let limit = match provider {
        "zai" | "zhipuai" | "" if is_glm(model) => glm_limit(
            session,
            positive_setting("CODETETHER_GLM_5_4_MAX_TOKENS"),
            length_retries,
        ),
        _ => session,
    };
    cap_for_window(limit, context_window_for_model(model))
}

fn is_glm(model: &str) -> bool {
    let name = model
        .strip_prefix("zai/")
        .or_else(|| model.strip_prefix("zhipuai/"))
        .unwrap_or(model);
    name.eq_ignore_ascii_case("glm-5.4")
}

pub(super) fn glm_limit(session: usize, pinned: Option<usize>, retries: u8) -> usize {
    if let Some(limit) = pinned {
        return limit;
    }
    let base = session.max(GLM_DEFAULT);
    let increased = base.saturating_mul(1 << retries.min(2));
    base.max(increased.min(GLM_RETRY_CEILING))
}
