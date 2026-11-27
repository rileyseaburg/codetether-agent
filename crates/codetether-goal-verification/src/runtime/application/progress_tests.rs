//! Regression source only: raw swarm events cannot leak into progress metadata.
use super::{progress, progress_bridge};
use codetether_swarm_core::SwarmEvent;
use codetether_verifier_state::observation::{ObservationStore, ToolKind};
use std::{sync::Arc, time::Duration};

#[test]
fn output_and_unknown_tool_names_are_not_retained() {
    let store = Arc::new(ObservationStore::default());
    let ticket = store.start();
    progress::record(
        &ticket.progress(),
        SwarmEvent::AgentToolCall {
            subtask_id: "private-id".into(),
            tool_name: "secret-tool-name".into(),
        },
    );
    progress::record(
        &ticket.progress(),
        SwarmEvent::AgentOutput {
            subtask_id: "private-id".into(),
            output: "private-reasoning-and-evidence".into(),
        },
    );
    let snapshot = store.latest().unwrap().progress;
    assert_eq!(snapshot.tool, Some(ToolKind::Other));
    assert_eq!(snapshot.counts.tools_started, 1);
    let wire = serde_json::to_string(&snapshot).unwrap();
    assert!(!wire.contains("secret"));
    assert!(!wire.contains("private"));
}

#[tokio::test(start_paused = true)]
async fn closed_event_stream_does_not_spin_or_change_the_result() {
    let store = Arc::new(ObservationStore::default());
    let ticket = store.start();
    let (sender, receiver) = tokio::sync::mpsc::channel(1);
    drop(sender);
    let work = async {
        tokio::time::sleep(Duration::from_millis(1)).await;
        42
    };
    let result = tokio::time::timeout(
        Duration::from_secs(1),
        progress_bridge::run(ticket.progress(), receiver, work),
    )
    .await
    .unwrap();
    assert_eq!(result, 42);
}
