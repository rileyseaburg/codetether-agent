#![cfg(unix)]
#[path = "task_tool/host.rs"]
mod host;
#[path = "task_tool/server.rs"]
mod server;
mod support;
use codetether_goal_core::TaskLog;
use codetether_task_store_service::Store;
use serde_json::json;
use std::os::unix::net::UnixListener;

#[tokio::test]
async fn session_task_completion_uses_the_service_verdict_not_the_client() {
    for accepted in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let socket = directory.path().join("socket");
        let listener = UnixListener::bind(&socket).unwrap();
        let store = Store::new(directory.path().join("private"));
        support::call(&store, Some(support::add()), false).unwrap();
        let server = server::start(listener, store, accepted);
        let log = TaskLog::protected("/workspace/session.tasks.jsonl", socket);
        let result = codetether_session_task::dispatch::<host::NoClientReviewer>(
            &log,
            json!({"action":"task_status", "id":"REQ-1", "status":"done", "note":"evidence"}),
        )
        .await;
        let store = server.join().unwrap();
        if accepted {
            assert!(result.unwrap().success);
            let history = support::call(&store, None, false).unwrap().events;
            assert_eq!(history.len(), 2);
            assert!(
                history[1]["note"]
                    .as_str()
                    .unwrap()
                    .contains("Service verification")
            );
        } else {
            assert!(
                result
                    .unwrap_err()
                    .to_string()
                    .contains("independent review rejected")
            );
            assert_eq!(support::call(&store, None, false).unwrap().events.len(), 1);
        }
    }
}
