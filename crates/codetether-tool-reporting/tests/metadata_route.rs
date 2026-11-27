use codetether_session_events::SessionEvent;
use codetether_tool_progress::with_metadata;
use codetether_tool_reporting::metadata_route;
use serde_json::json;

#[test]
fn delivery_uses_bound_identity_and_drops_backpressure() {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<SessionEvent<()>>(1);
    let route = metadata_route("trusted-call", "session_task", &tx);
    route.send(json!({"tool_call_id": "forged"}));
    route.send(json!({"dropped": true}));
    let SessionEvent::ToolCallMetadata {
        tool_call_id,
        name,
        metadata,
    } = rx.try_recv().unwrap()
    else {
        panic!("unexpected event")
    };
    assert_eq!(tool_call_id, "trusted-call");
    assert_eq!(name, "session_task");
    assert_eq!(metadata["tool_call_id"], "forged");
    assert!(rx.try_recv().is_err());
    drop(rx);
    route.send(json!({"closed": true}));
}

#[test]
fn late_clone_cannot_publish_after_invocation_scope_returns() {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<SessionEvent<()>>(2);
    let route = metadata_route("trusted-call", "session_task", &tx);
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(with_metadata(Some(route.clone()), async {
            route.send(json!({"during": true}));
        }));
    route.send(json!({"after": true}));
    assert!(rx.try_recv().is_ok());
    assert!(rx.try_recv().is_err());
}
