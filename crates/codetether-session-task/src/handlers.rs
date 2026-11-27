//! Per-action handlers for the `session_task` tool.

#[path = "handlers/goal.rs"]
mod goal;
#[path = "handlers/list.rs"]
mod list_handler;
#[path = "handlers/status_parse.rs"]
mod status_parse;
#[path = "handlers/task.rs"]
mod task;
#[path = "handlers/task_review.rs"]
mod task_review;

#[path = "handlers/set.rs"]
mod set_handler;
pub(super) use goal::{clear_goal, reaffirm};
pub(super) use list_handler::list;
pub(super) use set_handler::set_goal;
pub(super) use task::task_add;
#[path = "handlers/task_status.rs"]
mod task_status;
pub(super) use task_status::task_status;
#[path = "handlers/complete.rs"]
mod complete;
pub(super) use complete::complete_goal;
#[path = "handlers/clear_guard.rs"]
mod clear_guard;
#[path = "handlers/set_guard.rs"]
mod set_guard;

#[path = "handlers/task_snapshot.rs"]
mod task_snapshot;
