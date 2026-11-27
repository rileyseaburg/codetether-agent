//! Verifier charter and mandatory goal-turn instructions in one system prompt.
pub use crate::user_prompt;
use codetether_goal_core::GoalStatus;
use std::path::Path;

/// Build the verifier system prompt with repository and goal instructions.
/// # Arguments
/// `workspace` and `model` identify the verifier context; `claimed` selects its charter.
/// # Returns
/// The direct-worker prompt followed by the independent-verification charter.
/// # Examples
/// ```no_run
/// let prompt = codetether_goal_verification::runtime::application::prompt::system_prompt(
///     std::path::Path::new("."), "model", codetether_goal_core::GoalStatus::Complete);
/// assert!(!prompt.is_empty());
/// ```
pub fn system_prompt(workspace: &Path, model: &str, claimed: GoalStatus) -> String {
    crate::system_prompt(workspace, model, claimed, verifier_base)
}

/// Build the explicitly selected receipt-aware policy without the legacy charter.
/// # Arguments
/// `workspace` and `model` retain the same runtime restrictions as fresh review.
/// # Returns
/// The runtime base and matching versioned coverage charter.
/// # Examples
/// `receipt_prompt(workspace, model)` is used only for opt-in shadow review.
pub fn receipt_prompt(workspace: &Path, model: &str) -> String {
    let charter = crate::incremental::CHARTER;
    let base = verifier_base(
        "goal-verifier",
        Some("Independent receipt-aware verifier"),
        workspace,
        model,
        charter,
        false,
        false,
    );
    format!("{base}\n\n{charter}")
}

fn verifier_base(
    id: &str,
    specialty: Option<&str>,
    workspace: &Path,
    model: &str,
    instruction: &str,
    read_only: bool,
    expects_changes: bool,
) -> String {
    codetether_swarm_tool::prompt::application::build(
        id,
        specialty,
        workspace,
        model,
        instruction,
        read_only,
        expects_changes,
        false,
    )
}
