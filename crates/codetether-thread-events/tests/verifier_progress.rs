use codetether_session_events::SessionEvent;
use codetether_thread_events::{ThreadEventContext, ThreadEventMapper};
#[test]
fn transient_progress_remains_mappable_for_live_consumers() {
    let mut mapper =
        ThreadEventMapper::with_timestamp(ThreadEventContext::new("session", "turn"), 1);
    let event = SessionEvent::<()>::ToolCallMetadata {
        tool_call_id: "call".into(),
        name: "session_task".into(),
        metadata: serde_json::json!({"verifier_progress": {"version": 1, "progress": {"stage": "queued"}}}),
    };
    assert!(!event.is_durable());
    let mapped = mapper.map_session_event(&event);
    assert_eq!(mapped.len(), 1);
    assert_eq!(mapped[0].kind, "tool.metadata");
    assert_eq!(mapped[0].payload["tool_call_id"], "call");
    assert_eq!(
        mapped[0].payload["metadata"]["verifier_progress"]["version"],
        1
    );
}
