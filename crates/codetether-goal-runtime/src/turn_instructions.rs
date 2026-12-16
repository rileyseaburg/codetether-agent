//! Shared goal-maintenance and BDD/TDD instructions for normal and delegated agents.
//!
//! [`append`] adds the turn-boundary and software-delivery contracts without creating goals,
//! changing budgets, or mutating the session task log.

const INSTRUCTIONS: &str = include_str!("turn_instructions.md");
const DEVELOPMENT: &str = include_str!("development_instructions.md");

/// Append the goal-maintenance and software-delivery contracts once to a prompt.
///
/// # Arguments
///
/// * `prompt` — Existing agent instructions, including any goal governance.
///
/// # Returns
///
/// The prompt with the shared contract, preserving all existing instructions.
///
/// # Examples
///
/// An existing persona prompt keeps its instructions before the shared block:
///
/// ```text
/// Existing agent instructions
///
/// ## Session Goal Maintenance — Every Turn
/// ```
pub fn append(mut prompt: String) -> String {
    if !prompt.contains(INSTRUCTIONS.trim()) {
        prompt.push_str("\n\n");
        prompt.push_str(INSTRUCTIONS);
    }
    append_development(prompt)
}

/// Retain software-delivery requirements when the session has no goal or tasks.
///
/// # Arguments
/// * `prompt` — The existing coding instructions.
/// # Returns
/// The prompt with a single copy of the software-delivery contract.
/// # Examples
/// ```
/// use codetether_goal_runtime::turn_instructions::append_development;
/// let prompt = append_development("Project rules".into());
/// assert_eq!(append_development(prompt.clone()), prompt);
/// ```
pub fn append_development(mut prompt: String) -> String {
    if !prompt.contains(DEVELOPMENT.trim()) {
        prompt.push_str("\n\n");
        prompt.push_str(DEVELOPMENT);
    }
    prompt
}

#[cfg(test)]
#[path = "turn_instructions_tests.rs"]
mod tests;

/// Give local coding models a stable workflow when the runtime supplies live task state.
///
/// # Arguments
/// * `base` — Project and evidence instructions.
/// # Returns
/// The coding contract, with goal journal reads handled by the host.
/// # Examples
/// ```
/// let rules = codetether_goal_runtime::turn_instructions::local_coding("Rules".into());
/// assert!(rules.contains("session_task"));
/// ```
pub fn local_coding(mut base: String) -> String {
    base.push_str("\n\nActivate tools by name via list_tools. Respect corrections, permissions, holds and review. \
Change goals or budgets only on request. Check interrupted work.\n\
Before edits save Given/When/Then via session_task task_add. Test red then green. \
Verify and log evidence or blockers via task_status.");
    base
}
