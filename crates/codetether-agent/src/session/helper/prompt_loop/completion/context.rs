//! Native initial context derivation for one completion step.
use super::super::super::request_state::{self, greeting};
use super::super::Runner;
use anyhow::Result;
pub(super) use codetether_prompt_loop::completion::Attempt;

/// Derives the initial request context for `step`.
///
/// # Errors
///
/// Returns an error when context derivation fails.
pub(super) async fn new(runner: &mut Runner<'_>, step: usize) -> Result<Attempt> {
    // Steering and subagent notices may have changed the turn since selection.
    if runner.greeting && !greeting::current(runner.inner.session) {
        let m = &runner.inner.model;
        let step = request_state::build_provider_step_state(
            m.provider.clone(),
            &m.provider_name,
            &m.model_id,
            runner.inner.session,
        );
        runner.inner.model = super::super::model::ModelState::new(
            m.provider_name.clone(),
            m.model_id.clone(),
            m.provider.clone(),
            step,
        );
        runner.greeting = false;
    }
    let policy =
        crate::session::effective_policy(runner.inner.session, &runner.inner.model.model_id);
    let derived = super::derived::derive(runner, policy, None).await?;
    let proactive = if runner.greeting || runner.inner.session.agent == "chat" {
        None
    } else {
        super::derived::lsp(runner, step).await
    };
    let bucket = crate::session::bucket_for_messages(runner.inner.session.history());
    Ok(Attempt {
        derived,
        proactive,
        bucket,
        policy,
        count: 0,
        upstream_retries: 0,
    })
}
