use codetether_goal_core::{
    Task, TaskEvent, TaskLog,
    review::{ReviewRecord, ReviewRequest},
};
use codetether_review_coordinator::{Outcome, Runner};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::Notify;
#[derive(Default)]
pub struct TestRunner {
    pub entered: Notify,
    pub release: Notify,
    pub active: Arc<AtomicBool>,
}
struct Active(Arc<AtomicBool>);
impl Drop for Active {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
#[async_trait::async_trait]
impl Runner for TestRunner {
    async fn snapshot(&self, _: &ReviewRecord) -> anyhow::Result<String> {
        Ok("immutable-input".into())
    }
    async fn verify(&self, _: &Task, _: &ReviewRecord) -> anyhow::Result<Outcome> {
        self.active.store(true, Ordering::SeqCst);
        let _active = Active(self.active.clone());
        self.entered.notify_one();
        self.release.notified().await;
        Ok(Outcome {
            accepted: true,
            report: "independent pass".into(),
            identity: "test-verifier".into(),
        })
    }
}
pub async fn setup(path: &std::path::Path) -> (TaskLog, ReviewRequest) {
    let log = TaskLog::local(path.join("tasks.jsonl"));
    log.append(&TaskEvent::TaskAdded {
        at: chrono::Utc::now(),
        id: "t".into(),
        content: "verify".into(),
        parent_id: None,
    })
    .await
    .unwrap();
    let request = ReviewRequest {
        request_id: "request".into(),
        task_id: "t".into(),
        expected_revision: 1,
        evidence: "test evidence".into(),
        workspace: path.to_str().unwrap().into(),
        policy: "v2".into(),
        session_id: "session".into(),
        deadline_ms: chrono::Utc::now().timestamp_millis() + 10000,
    };
    (log, request)
}
