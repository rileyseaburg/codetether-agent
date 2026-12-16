//! Model selection for the independent goal verifier.

/// Environment variable naming the verifier model, e.g. `openai/gpt-5`.
///
/// Setting it to a different model than the worker makes the second
/// opinion come from a different LLM.
pub const VERIFIER_MODEL_ENV: &str = "CODETETHER_GOAL_VERIFIER_MODEL";

/// Pick the verifier model from the available candidates.
///
/// Precedence: explicit override, then the configured default when it
/// differs from the worker, then the worker's current model as a last
/// resort. Blank values are skipped.
///
/// # Arguments
///
/// * `override_model` — Value of [`VERIFIER_MODEL_ENV`], if set.
/// * `current` — The model the worker agent is running on.
/// * `default` — The configured default model.
///
/// # Returns
///
/// The chosen model, or `None` when every candidate is missing or blank.
///
/// # Examples
///
/// ```rust
/// use codetether_verifier_state::select_verifier_model;
///
/// assert_eq!(select_verifier_model(Some("b/m2"), Some("a/m1"), None), Some("b/m2".into()));
/// assert_eq!(select_verifier_model(Some("  "), Some("a/m1"), None), Some("a/m1".into()));
/// assert_eq!(select_verifier_model(None, Some("a/m1"), Some("c/m3")), Some("c/m3".into()));
/// assert_eq!(select_verifier_model(None, None, Some("c/m3")), Some("c/m3".into()));
/// assert_eq!(select_verifier_model(None, None, None), None);
/// ```
pub fn select_verifier_model(
    override_model: Option<&str>,
    current: Option<&str>,
    default: Option<&str>,
) -> Option<String> {
    crate::attempts::verifier_model_attempts(override_model, current, default)
        .first()
        .cloned()
}

/// Resolve the verifier model from the TUI selection, environment, worker, and config.
///
/// Precedence: TUI selection ([`set_verifier_model`](super::set_verifier_model)),
/// then [`VERIFIER_MODEL_ENV`], then a configured default that differs from
/// the worker, then the worker model. A self-review is logged as a warning.
///
/// # Errors
///
/// Returns an error if configuration cannot be loaded or no model is found.
///
/// # Examples
///
/// ```rust,no_run
/// # tokio::runtime::Runtime::new().unwrap().block_on(async {
/// use codetether_verifier_state::resolve_verifier_model;
///
/// let model = resolve_verifier_model(Some("openai/gpt-5")).await.unwrap();
/// assert!(!model.is_empty());
/// # });
/// ```
pub async fn resolve_verifier_model(current: Option<&str>) -> anyhow::Result<String> {
    let mut attempts = crate::attempts::resolve_verifier_model_attempts(current).await?;
    // The resolver errors instead of returning an empty list.
    let model = attempts.remove(0);
    super::warn_if_self_review(&model, current);
    Ok(model)
}
