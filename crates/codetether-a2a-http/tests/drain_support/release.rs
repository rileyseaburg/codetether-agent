//! Submit a terminal outcome through the actual release adapter.
use codetether_a2a_http::worker::{
    completion::{self, ReleaseTarget},
    output::Target,
};
use codetether_a2a_worker_core::{
    outcome::TaskOutcome,
    task_timeline::{TaskProgressState, TaskTimeline},
};
use std::sync::Arc;
pub async fn send(target: Target, mut timeline: TaskTimeline) -> anyhow::Result<()> {
    completion::release_handled_task(
        ReleaseTarget {
            client: &target.client,
            server: &target.server,
            token: &target.token,
            worker_id: &target.worker_id,
        },
        "task",
        TaskOutcome {
            status: "completed",
            result: None,
            error: None,
            session_id: None,
        },
        &mut timeline,
        &Arc::new(tokio::sync::Mutex::new(TaskProgressState::default())),
    )
    .await
}
