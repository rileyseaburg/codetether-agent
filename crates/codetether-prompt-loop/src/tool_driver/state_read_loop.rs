//! Terminal, non-provider failure for repeated unchanged bookkeeping reads.

/// The agent exhausted its unchanged goal/task polling allowance.
///
/// This is not a provider outage or task completion. The runtime records the
/// rejected tool result and returns this error rather than buying another model
/// iteration. New human input or genuine new evidence reopens the durable guard.
///
/// # Examples
/// ```
/// use codetether_prompt_loop::tool_driver::StateReadLoop;
/// let error = StateReadLoop("REPEATED_STATE_READ: unchanged tasks".into());
/// assert!(error.to_string().contains("Bookkeeping loop stopped"));
/// ```
#[derive(Debug, thiserror::Error)]
#[error(
    "Bookkeeping loop stopped: {0}. No repeated read was executed. Use the existing state to advance the task or request the specific missing authorization once; do not resume unchanged polling."
)]
pub struct StateReadLoop(pub String);
