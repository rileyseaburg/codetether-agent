//! Keep the stable instructions and the latest live evidence in separate blocks.
use super::{Runner, phase::Phase};
use crate::session::tasks;
use codetether_provider_core::runtime_context;

pub(super) fn refresh(runner: &mut Runner<'_>, phase: Phase) -> bool {
    let session = &*runner.inner.session;
    let model = &mut runner.inner.model;
    let base = &model.step.system_prompt;
    let prompt = match tasks::TaskLog::for_session(&session.id) {
        Ok(log) => codetether_goal_runtime::compose_local(base.clone(), &log),
        Err(_) => tasks::runtime::compose(base, &session.id),
    };
    let (_, snapshot) = runtime_context::split(&prompt);
    let active = snapshot.is_some();
    let mut notes = Vec::new();
    if phase == Phase::Verify {
        notes.push("Verify the edit with a focused check allowed by the user. Retain actual results and report any checks you could not run.".to_owned());
    }
    if let Some(note) = &runner.inference.resume {
        notes.push(note.clone());
    }
    if let Some(pending) = session.commands.continuation() {
        notes.push(pending);
    }
    model.system_prompt = if notes.is_empty() {
        prompt
    } else {
        runtime_context::extend(&prompt, &notes.join("\n"))
    };
    active
}
