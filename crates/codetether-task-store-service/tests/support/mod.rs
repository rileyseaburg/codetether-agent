#![allow(dead_code)]
use codetether_task_store_client::{Operation, Request, Response};
use codetether_task_store_service::{Reviewer, Store};
use serde_json::{Value, json};

pub struct Review(pub bool);
impl Reviewer for Review {
    fn verify(&self, task: &codetether_goal_core::Task, _: &str) -> anyhow::Result<String> {
        assert_eq!(
            task.content,
            "Given a draft, when saved and reopened, then restore it"
        );
        anyhow::ensure!(self.0, "independent review rejected completion");
        Ok("independent acceptance scenarios passed".into())
    }
}
pub fn add() -> Value {
    json!({"kind":"task_added", "at":"2026-11-22T00:00:00Z", "id":"REQ-1",
        "content":"Given a draft, when saved and reopened, then restore it", "parent_id":null})
}
pub fn status(value: &str) -> Value {
    json!({"kind":"task_status", "at":"2026-11-22T00:00:00Z", "id":"REQ-1", "status":value, "note":"test evidence"})
}
pub fn call(store: &Store, event: Option<Value>, accepted: bool) -> anyhow::Result<Response> {
    let action = event.map_or(Operation::Read, |event| Operation::Append { event });
    store.handle(
        1000,
        Request {
            key: "/workspace/session.tasks.jsonl".into(),
            action,
        },
        &Review(accepted),
    )
}
