#![cfg(unix)]
mod command_support;
use codetether_command_session::Registry;
use command_support::Catalog;
use serde_json::json;
use std::sync::Arc;
#[tokio::test]
async fn rebuild_preserves_handle_and_unread_output_without_rerunning() {
    let commands = Arc::new(Registry::default());
    let catalog = Catalog::new(commands.clone());
    let dir = tempfile::tempdir().unwrap();
    let result = catalog
        .tool("exec_command")
        .execute(json!({
            "cmd": "printf x >> runs; while [ ! -e release ]; do sleep 0.02; done; printf finished-once",
            "workdir": dir.path(), "yield_time_ms": 250
        }))
        .await
        .unwrap();
    let id = result.metadata["session_id"].as_u64().unwrap();
    assert_eq!(commands.pending(), vec![id]);
    drop(catalog);
    std::fs::write(dir.path().join("release"), "").unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(800)).await;
    let continuation = commands.continuation().unwrap();
    assert!(continuation.contains(&format!("[{id}]")));
    let foreign = Catalog::new(Arc::new(Registry::default()));
    assert!(command_support::rejects_handle(&foreign, id).await);
    let rebuilt = Catalog::new(commands.clone());
    let result = rebuilt
        .tool("write_stdin")
        .execute(json!({"session_id": id}))
        .await
        .unwrap();
    assert!(result.success);
    assert_eq!(result.metadata["exit_code"], json!(0));
    assert!(result.output.contains("finished-once"));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("runs")).unwrap(),
        "x"
    );
    assert!(commands.pending().is_empty());
    assert!(commands.continuation().is_none());
}
