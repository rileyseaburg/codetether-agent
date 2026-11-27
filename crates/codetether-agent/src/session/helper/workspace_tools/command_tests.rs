//! Regression for retaining command handles through native registry reconstruction.
use super::super::prompt_events_test_provider::StreamContextErrorProvider;
use crate::session::Session;
use std::sync::Arc;
#[tokio::test]
async fn native_registry_rebuild_retains_command_handle() {
    let session = Session::default();
    let cwd = std::env::current_dir().unwrap();
    let build = || {
        super::registry_for_cwd(
            Arc::new(StreamContextErrorProvider::new()),
            "test",
            &cwd,
            true,
            false,
            session.commands.clone(),
        )
    };
    let first = build();
    let command = codetether_command_session::spawn_direct(
        "sh",
        &["-c".into(), "printf retained-command".into()],
        &cwd,
        false,
        &[],
    )
    .await
    .unwrap();
    let id = session.commands.insert(command).await.unwrap();
    drop(first);
    let second = build();
    let result = second
        .get("write_stdin")
        .unwrap()
        .execute(serde_json::json!({"session_id": id}))
        .await
        .unwrap();
    assert!(result.success);
    assert!(result.output.contains("retained-command"));
    assert!(session.commands.pending().is_empty());
}
