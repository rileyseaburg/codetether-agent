#![cfg(unix)]
mod support;
use codetether_goal_core::{TaskEvent, TaskLog};
use codetether_task_store_client::{Request, Response};
use codetether_task_store_service::Store;
use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
};

#[tokio::test]
async fn runtime_uses_service_history_and_fails_closed_when_service_disappears() {
    let directory = tempfile::tempdir().unwrap();
    let socket = directory.path().join("socket");
    let path = directory.path().join("session.tasks.jsonl");
    let listener = UnixListener::bind(&socket).unwrap();
    let store = Store::new(directory.path().join("private"));
    let server = std::thread::spawn(move || {
        for _ in 0..4 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut input = Vec::new();
            stream.read_to_end(&mut input).unwrap();
            let request: Request = serde_json::from_slice(&input).unwrap();
            let response: Response = store
                .handle(1000, request, &support::Review(false))
                .unwrap();
            stream
                .write_all(&serde_json::to_vec(&response).unwrap())
                .unwrap();
        }
    });
    let log = TaskLog::protected(&path, &socket);
    assert!(log.read_all().await.unwrap().is_empty());
    let event: TaskEvent = serde_json::from_value(support::add()).unwrap();
    log.append(&event).await.unwrap();
    std::fs::write(&path, "forged local history\n").unwrap();
    assert_eq!(log.read_all_blocking().unwrap().len(), 1);
    server.join().unwrap();
    assert!(log.read_all().await.is_err());
    assert!(log.append(&event).await.is_err());
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        "forged local history\n"
    );
}
