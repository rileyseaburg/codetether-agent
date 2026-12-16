//! Select limits, schemas and live evidence before the shared context selector runs.
use super::{Runner, budget::Budget, checkpoint, enabled, phase, pressure, tools};
use anyhow::{Result, ensure};

mod journal;
mod window;

pub(in super::super) async fn prepare(runner: &mut Runner<'_>) -> Result<()> {
    if !enabled(runner) {
        runner.inference = Default::default();
        return Ok(());
    }
    let first = window::resolve(runner).await;
    if first {
        checkpoint::restore(runner);
    }
    let available = pressure::available().unwrap_or(u64::MAX);
    let state = &mut runner.inference;
    state.pressure = available < 2 * 1024 * 1024 * 1024;
    let requested =
        codetether_context_policy::derivation::completion_limit::session_completion_max_tokens();
    let budget = Budget::new(state.capacity, requested, state.pressure);
    state.budget = Some(budget);
    let phase = phase::select(&runner.inner.session.messages);
    state.thinking = Some(phase.thinking());
    let pressure = state.pressure;
    tracing::debug!(?phase, ?budget, pressure, "Local coding step");
    let active = journal::refresh(runner, phase);
    tools::refresh(runner, active);
    let session = &*runner.inner.session;
    let changed = session
        .metadata
        .local_checkpoint
        .as_ref()
        .is_none_or(|old| old.messages != session.message_count());
    checkpoint::record(runner);
    if first || changed || available < 512 * 1024 * 1024 {
        runner.inner.session.save().await?;
    }
    ensure!(
        available >= 512 * 1024 * 1024,
        "Local inference paused below 512 MiB available memory. Session saved. Resume after freeing memory."
    );
    ensure!(
        budget.input > 0,
        "Local model has insufficient context for a coding request"
    );
    Ok(())
}
