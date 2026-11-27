//! A delayed verifier must not overwrite a newer task transition.
mod support;
use codetether_task_store_client::{Operation, Request};
use codetether_task_store_service::{Reviewer, Store};
use std::sync::{Arc, Mutex, mpsc};

struct PausedReview(mpsc::Sender<()>, Mutex<mpsc::Receiver<()>>);
impl Reviewer for PausedReview {
    fn verify(&self, _: &codetether_goal_core::Task, _: &str) -> anyhow::Result<String> {
        self.0.send(())?;
        self.1.lock().unwrap().recv()?;
        Ok("independent pass".into())
    }
}

#[test]
fn changed_task_rejects_a_late_passing_review() {
    let directory = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::new(directory.path().into()));
    support::call(&store, Some(support::add()), false).unwrap();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let worker_store = store.clone();
    let worker = std::thread::spawn(move || {
        worker_store.handle(
            1000,
            Request {
                key: "/workspace/session.tasks.jsonl".into(),
                action: Operation::Append {
                    event: support::status("done"),
                },
            },
            &PausedReview(entered_tx, Mutex::new(release_rx)),
        )
    });
    entered_rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    support::call(&store, Some(support::status("cancelled")), false).unwrap();
    release_tx.send(()).unwrap();
    let result = worker.join().unwrap();
    assert!(
        result.is_err(),
        "a stale PASS must not overwrite cancellation"
    );
    let events = support::call(&store, None, false).unwrap().events;
    assert_eq!(events.last().unwrap()["status"], "cancelled");
}
