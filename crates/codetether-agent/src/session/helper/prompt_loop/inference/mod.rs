//! Session-local Qwen coding policy. Resolve the working set before selection.
use super::Runner;
use crate::session::DerivePolicy;
mod budget;
mod checkpoint;
mod context;
mod files;
mod phase;
mod pressure;
mod tools;
pub(super) mod working_set;
pub(super) use checkpoint::{finish, record};
mod limit;
pub(super) use context::prepare;
pub(super) use limit::{fit_extras, limit};

#[derive(Default)]
pub(super) struct Controller {
    target: String,
    capacity: usize,
    packed: Option<working_set::Packed>,
    budget: Option<budget::Budget>,
    resume: Option<String>,
    pub(super) pressure: bool,
    pub(super) thinking: Option<bool>,
}

pub(super) fn enabled(runner: &Runner<'_>) -> bool {
    !runner.greeting
        && matches!(runner.inner.session.agent.as_str(), "build" | "default")
        && codetether_provider_openai::is_qwen4_provider(&runner.inner.model.provider_name)
}

/// Keep optional recall and diagnostics out of the initial Qwen4 prompt.
pub(super) fn prefetch(runner: &Runner<'_>) -> bool {
    !runner.inference.pressure && (!enabled(runner) || runner.inner.session.message_count() > 1)
}

pub(super) fn policy(runner: &Runner<'_>, policy: DerivePolicy) -> DerivePolicy {
    if let DerivePolicy::Incremental { budget_tokens } = policy
        && let Some(budget) = runner.inference.budget
        && enabled(runner)
    {
        return DerivePolicy::Incremental {
            budget_tokens: budget_tokens.min(budget.input),
        };
    }
    policy
}

impl Controller {
    pub(super) fn resumed(&mut self) {
        self.resume = None;
    }
}
