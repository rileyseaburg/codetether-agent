//! Event dispatch for task-state folding.

use super::{TaskState, goal, task};
use crate::TaskEvent;
#[path = "goal_assignment.rs"]
mod assignment;
#[path = "goal_status_checked.rs"]
mod checked;
#[path = "goal_declaration.rs"]
mod declaration;

impl TaskState {
    pub(super) fn apply(&mut self, event: &TaskEvent) {
        match event {
            TaskEvent::GoalSet { .. } => declaration::apply(self, event),
            TaskEvent::GoalAssigned(owner) => assignment::apply(self, owner),
            TaskEvent::GoalRuntime(update) => goal::runtime(self, update),
            TaskEvent::GoalUsage(charge) => self.apply_usage(charge),
            TaskEvent::GoalStatusChecked(update) => checked::apply(self, update),
            TaskEvent::AnswerReview(update) => super::answer_review::apply(self, update),
            TaskEvent::GoalReaffirmed(note) => goal::reaffirm(self, note.at),
            TaskEvent::GoalCleared { .. } => {
                self.goal = None;
                self.goal_owner = None;
                self.answer_review = None;
            }
            TaskEvent::TaskAdded {
                id,
                content,
                parent_id,
                ..
            } => {
                task::add(self, id, content, parent_id);
                crate::review::advance(self, id);
            }
            TaskEvent::TaskStatus {
                id, status, note, ..
            } => {
                task::status(self, id, status, note);
                crate::review::advance(self, id);
            }
            TaskEvent::TaskReview(event) => crate::review::apply(self, event),
            TaskEvent::DriftDetected(_) => {}
            TaskEvent::GoalEdited(edit) => goal::edit(self, edit),
        }
    }
}
