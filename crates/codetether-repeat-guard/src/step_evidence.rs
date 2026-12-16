//! In-process evidence counters for comparing two points in a prompt run.

/// A snapshot of outcomes since the session was loaded. Compare snapshots
/// around a step rather than interpreting a transcript role as a success.
/// # Examples
/// ```
/// let snapshot = codetether_repeat_guard::StepEvidence::default();
/// assert_eq!(snapshot.discoveries, 0);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct StepEvidence {
    /// Successful non-waiting tool calls.
    pub successes: u64,
    /// New successful input/output pairs.
    pub discoveries: u64,
    /// Successful waits, which pause the inactivity counter.
    pub waits: u64,
    /// Trusted human interventions, excluding synthetic recovery prompts.
    pub human: u64,
}
