#![cfg(unix)]
mod support;
use codetether_goal_core::TaskLog;
use codetether_task_store_client::{Operation, Request};
use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
};

#[test]
fn existing_local_journal_cannot_be_silently_replaced_with_empty_remote_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("legacy.tasks.jsonl");
    let original = format!("{}\n", support::add());
    std::fs::write(&path, &original).unwrap();
    let socket = dir.path().join("socket");
    let listener = UnixListener::bind(&socket).unwrap();
    let server = std::thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut input = Vec::new();
            stream.read_to_end(&mut input).unwrap();
            let request: Request = serde_json::from_slice(&input).unwrap();
            assert!(matches!(request.action, Operation::Read));
            stream.write_all(br#"{"events":[],"error":null}"#).unwrap();
        }
    });
    let log = TaskLog::protected(&path, socket);
    assert!(
        log.read_all_blocking()
            .unwrap_err()
            .to_string()
            .contains("MIGRATION_REQUIRED")
    );
    let event = serde_json::from_value(support::add()).unwrap();
    assert!(log.append_blocking(&event).is_err());
    server.join().unwrap();
    assert_eq!(std::fs::read_to_string(path).unwrap(), original);
}
