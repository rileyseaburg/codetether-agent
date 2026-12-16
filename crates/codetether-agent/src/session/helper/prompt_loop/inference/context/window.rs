//! Resolve the loaded context once per selected target per human turn.
use super::Runner;
use codetether_provider_openai::QWEN4_DEFAULT_CONTEXT_WINDOW;

pub(super) async fn resolve(runner: &mut Runner<'_>) -> bool {
    let model = &runner.inner.model;
    let state = &mut runner.inference;
    let target = format!("{}/{}", model.provider_name, model.model_id);
    if state.target == target {
        return false;
    }
    let models = tokio::time::timeout(
        std::time::Duration::from_secs(2),
        model.provider.list_models(),
    )
    .await
    .ok()
    .and_then(Result::ok)
    .unwrap_or_default();
    let loaded = models
        .iter()
        .find(|item| item.id == model.model_id)
        .or_else(|| (models.len() == 1).then(|| &models[0]));
    state.capacity = loaded
        .map(|model| model.context_window)
        .filter(|window| *window > 0)
        .unwrap_or(QWEN4_DEFAULT_CONTEXT_WINDOW)
        .min(QWEN4_DEFAULT_CONTEXT_WINDOW);
    state.packed = None;
    state.target = target;
    state.resume = None;
    true
}
