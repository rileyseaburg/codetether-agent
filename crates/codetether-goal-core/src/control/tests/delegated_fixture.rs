//! Isolated delegated-goal journal fixtures.

pub(super) use super::fixture::{declaration, request};
use crate::{GoalAssignment, TaskEvent, TaskLog, TaskState};

pub(super) fn assignment(id: &str) -> TaskEvent {
    TaskEvent::GoalAssigned(GoalAssignment {
        at: super::fixture::state().goal.unwrap().set_at,
        goal_id: id.into(),
        parent_session_id: "parent-session".into(),
    })
}

pub(super) fn state() -> TaskState {
    TaskState::from_log(&[declaration(), assignment("goal")])
}

pub(super) async fn log() -> (tempfile::TempDir, TaskLog) {
    let directory = tempfile::tempdir().unwrap();
    let log = TaskLog::at(directory.path().join("child.tasks.jsonl"));
    log.append(&declaration()).await.unwrap();
    log.append(&assignment("goal")).await.unwrap();
    (directory, log)
}
