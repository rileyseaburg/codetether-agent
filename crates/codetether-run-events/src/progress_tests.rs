//! Local persistence regressions added without executing them.
use codetether_session_events::SessionEvent;
use codetether_thread_events::{ThreadEventContext, ThreadEventMapper};
use codetether_thread_store::ThreadStore;
use serde_json::json;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};

#[test]
fn progress_does_not_append_but_mixed_metadata_and_completion_do() {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let root = tempfile::tempdir().unwrap();
            let store = ThreadStore::new(root.path());
            let context = ThreadEventContext::new("session", "turn");
            let thread_id = context.thread_id.clone();
            let mapper = Arc::new(Mutex::new(ThreadEventMapper::with_timestamp(context, 1)));
            let (tx, rx) = mpsc::channel::<SessionEvent<()>>(4);
            tx.send(SessionEvent::ToolCallMetadata {
                tool_call_id: "call".into(),
                name: "session_task".into(),
                metadata: json!({"verifier_progress": {"version": 1}}),
            })
            .await
            .unwrap();
            tx.send(SessionEvent::ToolCallMetadata {
                tool_call_id: "call".into(),
                name: "session_task".into(),
                metadata: json!({"verifier_progress": {"version": 1}, "receipt": "durable"}),
            })
            .await
            .unwrap();
            tx.send(SessionEvent::ToolCallComplete {
                tool_call_id: "call".into(),
                name: "session_task".into(),
                output: "verified".into(),
                success: true,
                duration_ms: 1,
            })
            .await
            .unwrap();
            drop(tx);
            super::drain::run(rx, mapper, store.clone(), false)
                .await
                .unwrap();
            let events = store.read_thread(&thread_id).await.unwrap();
            let metadata: Vec<_> = events
                .iter()
                .filter(|event| event.kind == "tool.metadata")
                .collect();
            assert_eq!(metadata.len(), 1);
            assert_eq!(metadata[0].payload["metadata"]["receipt"], "durable");
            assert!(events.iter().any(|event| event.kind == "tool.completed"));
        });
}
