//! Recheck the complete payload against the loaded model after optional context.
use super::{Runner, enabled};
use anyhow::{Result, ensure};
use codetether_provider_core::{CompletionRequest, Message};

pub(in super::super) fn limit(runner: &Runner<'_>, request: &mut CompletionRequest) -> Result<()> {
    if let Some(budget) = runner.inference.budget
        && enabled(runner)
    {
        let used = codetether_request_tokens::estimate_request_tokens(
            "",
            &request.messages,
            &request.tools,
        );
        ensure!(
            used <= budget.input,
            "context window budget exceeded: local input {used} exceeds {}",
            budget.input
        );
        request.max_tokens = Some(
            request
                .max_tokens
                .unwrap_or(budget.output)
                .min(budget.output),
        );
    }
    Ok(())
}

/// Omit optional recall before it can overflow a smaller loaded window.
pub(in super::super) fn fit_extras(
    runner: &Runner<'_>,
    history: &[Message],
    extras: &mut Vec<Message>,
) {
    let Some(budget) = runner.inference.budget else {
        return;
    };
    let model = &runner.inner.model;
    let mut used = codetether_request_tokens::estimate_request_tokens(
        &model.system_prompt,
        history,
        &model.advertised,
    );
    extras.retain(|message| {
        let cost =
            codetether_request_tokens::estimate_tokens_for_messages(std::slice::from_ref(message));
        if cost > budget.input.saturating_sub(used) {
            return false;
        }
        used += cost;
        true
    });
}
