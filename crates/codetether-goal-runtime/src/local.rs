//! Local model projection of open work without modifying the durable journal.
use codetether_goal_core::{SessionTaskStatus, TaskLog, TaskState, governance_block};
use codetether_provider_core::runtime_context;

/// Include the full goal and active work plus a bounded queue of future tasks.
///
/// # Arguments
/// * `base` — Stable local coding instructions.
/// * `log` — Session task journal to read without modifying it.
/// # Returns
/// Current governance or the standard journal-unavailable warning.
/// # Examples
/// ```no_run
/// let log = codetether_goal_core::TaskLog::at("session.tasks.jsonl");
/// let prompt = codetether_goal_runtime::compose_local("Rules".into(), &log);
/// assert!(prompt.starts_with("Rules"));
/// ```
pub fn compose_local(base: String, log: &TaskLog) -> String {
    let (base, _) = runtime_context::split(&base);
    match crate::state_cache::load(log) {
        Ok(state) => render(base, state),
        Err(error) => crate::system_prompt::unavailable(base, &error),
    }
}

fn render(base: String, mut state: TaskState) -> String {
    let mut remaining = 4096usize;
    let mut omitted = 0usize;
    state.tasks.retain(|_, task| {
        if !matches!(task.status, SessionTaskStatus::Pending) {
            return true;
        }
        let cost = task.content.len() + task.id.len() + 12;
        if cost > remaining {
            omitted += 1;
            return false;
        }
        remaining -= cost;
        true
    });
    let mut snapshot = governance_block(&state).unwrap_or_default();
    if omitted > 0 {
        snapshot.push_str(&format!("\nPending work omitted from this view ({omitted} entries). Use session_task list before choosing further work or claiming completion."));
    }
    if snapshot.is_empty() {
        base
    } else {
        runtime_context::append(&base, &snapshot)
    }
}

#[cfg(test)]
mod tests;
