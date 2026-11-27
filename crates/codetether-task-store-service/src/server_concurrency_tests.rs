//! Real Unix streams remain responsive while another connection is in review.
use super::connection;
use crate::{Reviewer, Store};
use codetether_task_store_client::{Operation, Request};
use std::{
    io::{Read, Write},
    os::unix::net::UnixStream,
    sync::{Arc, Mutex, mpsc},
};
struct Slow(mpsc::Sender<()>, Mutex<mpsc::Receiver<()>>);
impl Reviewer for Slow {
    fn verify(&self, _: &codetether_goal_core::Task, _: &str) -> anyhow::Result<String> {
        self.0.send(())?;
        self.1.lock().unwrap().recv()?;
        Ok("independent pass".into())
    }
}
fn request(
    store: Arc<Store>,
    reviewer: Arc<Slow>,
    action: Operation,
) -> (UnixStream, std::thread::JoinHandle<()>) {
    let (mut client, server) = UnixStream::pair().unwrap();
    let thread = std::thread::spawn(move || {
        connection::handle(server, 1000, &store, reviewer.as_ref()).unwrap()
    });
    let request = Request {
        key: "/repo/tasks.jsonl".into(),
        action,
    };
    client
        .write_all(&serde_json::to_vec(&request).unwrap())
        .unwrap();
    client.shutdown(std::net::Shutdown::Write).unwrap();
    client
        .set_read_timeout(Some(std::time::Duration::from_secs(1)))
        .unwrap();
    (client, thread)
}
#[test]
fn read_connection_finishes_before_blocked_review_is_released() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::new(dir.path().into()));
    let (entered, waiting) = mpsc::channel();
    let (release, blocked) = mpsc::channel();
    let reviewer = Arc::new(Slow(entered, Mutex::new(blocked)));
    let add = serde_json::json!({"kind":"task_added","at":"2026-11-25T00:00:00Z","id":"t","content":"verify"});
    store
        .handle(
            1000,
            Request {
                key: "/repo/tasks.jsonl".into(),
                action: Operation::Append { event: add },
            },
            reviewer.as_ref(),
        )
        .unwrap();
    let done = serde_json::json!({"kind":"task_status","at":"2026-11-25T00:00:00Z","id":"t","status":"done","note":"evidence"});
    let (_done_client, done_thread) = request(
        store.clone(),
        reviewer.clone(),
        Operation::Append { event: done },
    );
    waiting
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    let (mut client, read_thread) = request(store, reviewer, Operation::Read);
    let mut bytes = Vec::new();
    let read = client.read_to_end(&mut bytes);
    release.send(()).unwrap();
    done_thread.join().unwrap();
    read_thread.join().unwrap();
    assert!(read.is_ok(), "metadata waited for the reviewer");
    let response: codetether_task_store_client::Response = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(response.events.len(), 1);
}
