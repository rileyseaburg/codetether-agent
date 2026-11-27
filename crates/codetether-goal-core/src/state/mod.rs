//! Materialized goal and task state reconstructed from the append-only log.

mod apply;
mod goal;
mod task;
mod types;

pub use types::{AnswerReview, Goal, Task, TaskState};
mod answer_review;
mod answer_review_begin;
mod answer_review_decision;
mod answer_review_resume;

use super::TaskEvent;

impl TaskState {
    /// Fold events in insertion order into the current state.
    pub fn from_log(events: &[TaskEvent]) -> Self {
        let mut state = Self::default();
        state.extend(events);
        state
    }

    /// Apply newly appended events without replaying the existing journal.
    /// # Arguments
    /// * `events` — Subsequent events in their original journal order.
    /// # Returns
    /// Updates this state using the same rules as [`Self::from_log`].
    /// # Examples
    /// ```
    /// let mut state = codetether_goal_core::TaskState::default();
    /// state.extend(&[]);
    /// assert!(state.goal.is_none());
    /// ```
    pub fn extend(&mut self, events: &[TaskEvent]) {
        events.iter().for_each(|event| self.apply(event));
    }

    /// Whether a queued, running, or finalizing task review still needs a verdict.
    ///
    /// # Returns
    /// `true` while any independent task review is active. Terminal reviews do
    /// not grant completion; they merely stop reserving the pending-review gate.
    /// # Examples
    /// Call this before requesting goal completion; replay checks it again so
    /// a review admitted during verification cannot be bypassed.
    pub fn has_pending_reviews(&self) -> bool {
        self.reviews
            .values()
            .any(|review| review.status.is_active())
    }
    /// Returns tasks that are pending or in progress, ordered by id.
    pub fn open_tasks(&self) -> Vec<&Task> {
        self.tasks
            .values()
            .filter(|task| task.status.is_open())
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod answer_review_test_support;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
