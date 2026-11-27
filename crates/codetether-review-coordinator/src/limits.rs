//! Operator-owned capacity limits, never deserialized from model arguments.
/// Bounded admission and worker policy.
/// # Examples
/// ```
/// let limits = codetether_review_coordinator::Limits::default();
/// assert_eq!(limits.workers, 2);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Maximum concurrently executing independent reviews.
    pub workers: usize,
    /// Maximum admitted jobs waiting for execution.
    pub queued: usize,
    /// Maximum waiting jobs per authenticated session.
    pub per_session: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            workers: 2,
            queued: 32,
            per_session: 8,
        }
    }
}
