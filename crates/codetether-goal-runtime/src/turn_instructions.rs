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
    if !prompt.contains(DEVELOPMENT.trim()) {
        prompt.push_str("\n\n");
        prompt.push_str(DEVELOPMENT);
    }
    prompt
}

#[cfg(test)]
#[path = "turn_instructions_tests.rs"]
mod tests;
