//! Count failed goal turns independently of their diagnostic category.
use super::signature;
use crate::LoopState;
pub(super) fn record(progress: &mut LoopState, error: &anyhow::Error) {
    progress.goal_failure_signature = Some(signature::of(error));
    progress.goal_failure_repeats = progress.goal_failure_repeats.saturating_add(1);
}
