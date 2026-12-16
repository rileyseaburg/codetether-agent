//! Ordered verifier model attempts for one verification.
//!
//! An explicit selection stands alone; the documented implicit precedence
//! supplies the candidates tried when a provider rejects the first choice.

use crate::{VERIFIER_MODEL_ENV, is_self_review, selected_verifier_model};

/// List the verifier models to try, in order, for one verification.
///
/// An explicit selection (TUI or [`VERIFIER_MODEL_ENV`]) is the only attempt:
/// an explicitly selected verifier is never silently substituted. Otherwise the
/// implicit precedence applies: the configured default when it differs from the
/// worker, then the worker's model, then the configured default. Blank values
/// are skipped and duplicates removed.
///
/// # Arguments
///
/// * `override_model` — Explicit selection, if any.
/// * `current` — The model the worker agent is running on.
/// * `default` — The configured default model.
///
/// # Returns
///
/// The ordered attempts. The first is what
/// [`select_verifier_model`](crate::select_verifier_model) returns.
///
/// # Examples
///
/// ```
/// use codetether_verifier_state::verifier_model_attempts;
///
/// assert_eq!(
///     verifier_model_attempts(None, Some("zai/glm-5.4"), Some("openai-codex/m")),
///     ["openai-codex/m", "zai/glm-5.4"]
/// );
/// assert_eq!(
///     verifier_model_attempts(Some("a/m1"), Some("zai/glm-5.4"), None),
///     ["a/m1"]
/// );
/// assert!(verifier_model_attempts(None, Some("  "), None).is_empty());
/// ```
pub fn verifier_model_attempts(
    override_model: Option<&str>,
    current: Option<&str>,
    default: Option<&str>,
) -> Vec<String> {
    if let Some(explicit) = override_model
        .map(str::trim)
        .filter(|model| !model.is_empty())
    {
        return vec![explicit.to_string()];
    }
    let independent = default.filter(|model| !is_self_review(model, current));
    let mut attempts = Vec::new();
    for model in [independent, current, default]
        .into_iter()
        .flatten()
        .map(str::trim)
    {
        if !model.is_empty() && !attempts.iter().any(|seen| seen == model) {
            attempts.push(model.to_string());
        }
    }
    attempts
}

/// Resolve the ordered verifier model attempts from the TUI selection,
/// environment, worker and configuration.
///
/// # Errors
///
/// Returns an error if configuration cannot be loaded or no model is found.
///
/// # Examples
///
/// ```rust,no_run
/// # tokio::runtime::Runtime::new().unwrap().block_on(async {
/// use codetether_verifier_state::resolve_verifier_model_attempts;
///
/// let attempts = resolve_verifier_model_attempts(Some("openai/gpt-5"))
///     .await
///     .unwrap();
/// assert!(!attempts.is_empty());
/// # });
/// ```
pub async fn resolve_verifier_model_attempts(current: Option<&str>) -> anyhow::Result<Vec<String>> {
    let override_model =
        selected_verifier_model().or_else(|| std::env::var(VERIFIER_MODEL_ENV).ok());
    let config = codetether_config::Config::load().await?;
    let attempts = verifier_model_attempts(
        override_model.as_deref(),
        current,
        config.default_model.as_deref(),
    );
    if attempts.is_empty() {
        anyhow::bail!("no model available for the goal verifier; set {VERIFIER_MODEL_ENV}");
    }
    Ok(attempts)
}
