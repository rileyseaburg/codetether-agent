//! Native insertion of shared thinking-only continuation guidance.
use super::super::Runner;
use crate::provider::CompletionResponse;

pub(super) fn continue_instead(
    runner: &mut Runner<'_>,
    response: &CompletionResponse,
) -> anyhow::Result<bool> {
    let inner = &mut runner.inner;
    let Some(text) = inner.progress.thinking_recovery(
        response,
        &inner.model.provider_name,
        &inner.model.model_id,
        inner.workspace.touched.len(),
    )?
    else {
        return Ok(false);
    };
    // Preserve assistant reasoning only for adapters that support replay of a
    // reasoning-only message. Never convert the hidden block to visible prose.
    if inner.model.provider.supports_reasoning_replay() {
        inner.session.add_message(response.message.clone());
    }
    super::nudge::add(runner, text);
    Ok(true)
}
