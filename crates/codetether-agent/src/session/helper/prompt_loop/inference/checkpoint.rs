//! Persist progress alongside the transcript, without replaying side effects.
use super::{Runner, enabled, files, tools};
use codetether_session_metadata::LocalCheckpoint;

mod resume;
pub(super) use resume::restore;
pub(in super::super) fn record(runner: &mut Runner<'_>) {
    if !enabled(runner) || runner.inference.target.is_empty() {
        return;
    }
    let inner = &mut runner.inner;
    let mut tracked = files::capture(&inner.workspace.cwd, &inner.workspace.touched);
    if let Some(old) = &inner.session.metadata.local_checkpoint
        && old.interrupted
        && old.target == runner.inference.target
        && old.workspace == inner.workspace.cwd
        && old.messages <= inner.session.message_count()
    {
        for (path, stamp) in &old.files {
            if tracked.len() >= 64 {
                break;
            }
            tracked.entry(path.clone()).or_insert(*stamp);
        }
    }
    inner.session.metadata.local_checkpoint = Some(LocalCheckpoint {
        target: runner.inference.target.clone(),
        workspace: inner.workspace.cwd.clone(),
        interrupted: true,
        messages: inner.session.message_count(),
        tools: tools::names(&inner.model),
        files: tracked,
        pending: inner.session.commands.pending().len(),
    });
}

pub(in super::super) fn finish(runner: &mut Runner<'_>) {
    if enabled(runner)
        && let Some(state) = &mut runner.inner.session.metadata.local_checkpoint
    {
        state.interrupted = false;
        state.files.clear();
        state.pending = 0;
    }
}
