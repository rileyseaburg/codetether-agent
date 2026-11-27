use codetether_session_events::SessionEvent;
use serde_json::{Value, json};
fn event(metadata: Value) -> SessionEvent<()> {
    SessionEvent::ToolCallMetadata {
        tool_call_id: "call".into(),
        name: "session_task".into(),
        metadata,
    }
}
#[test]
fn progress_only_metadata_is_transient_but_mixed_metadata_is_durable() {
    let progress = json!({"verifier_progress": {"version": 1, "progress": {"stage": "queued"}}});
    assert!(event(progress.clone()).is_verifier_progress());
    assert!(!event(progress.clone()).is_durable());
    let mut mixed = progress;
    mixed["receipt"] = json!("durable-result");
    assert!(!event(mixed.clone()).is_verifier_progress());
    assert!(event(mixed).is_durable());
    assert!(event(json!({"approval_request_id": "approval"})).is_durable());
}
#[test]
fn unsupported_versions_and_completion_keep_existing_durability() {
    assert!(event(json!({"verifier_progress": {"version": 2}})).is_durable());
    assert!(event(json!({"verifier_progress": null})).is_durable());
    assert!(
        SessionEvent::<()>::ToolCallComplete {
            tool_call_id: "call".into(),
            name: "session_task".into(),
            output: "done".into(),
            success: true,
            duration_ms: 1,
        }
        .is_durable()
    );
}
