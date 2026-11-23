//! Output transport preserves captured claim identity and checks receipts.
mod output_support;
use codetether_a2a_http::worker::{output, output_callback};
use serde_json::json;

#[tokio::test]
async fn output_requires_a_committed_receipt_and_claim_identity() {
    let (mut target, mut received, server) = output_support::server().await;
    let event = json!({"type":"tool.call","name":"shell","arguments":{"cmd":"test"}});
    assert_eq!(
        output::send_with_event(&target, "working".into(), Some(event.clone()))
            .await
            .unwrap(),
        7
    );
    let body = received.recv().await.unwrap();
    assert_eq!(body["run_id"], "first-run");
    assert_eq!(body["event"], event);
    let base = target.server.clone();
    for suffix in ["/deny", "/invalid"] {
        target.server = format!("{base}{suffix}");
        assert!(output::send(&target, "working".into()).await.is_err());
    }
    target.server = base;
    target.run_id.clear();
    assert!(output::send(&target, "working".into()).await.is_err());
    assert!(received.try_recv().is_err());
    server.abort();
}

#[tokio::test]
async fn callbacks_keep_the_run_captured_at_creation() {
    let (mut target, mut received, server) = output_support::server().await;
    let bus = codetether_bus_core::AgentBus::new().into_arc();
    let earlier = output_callback::build_output_callback(target.clone(), bus.clone());
    target.run_id = "second-run".into();
    let later = output_callback::build_event_sink(target, bus);
    earlier("old execution".into());
    let body = tokio::time::timeout(std::time::Duration::from_secs(5), received.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(body["run_id"], "first-run");
    later("new execution".into(), Some(json!({"type":"tool.result"})));
    let body = tokio::time::timeout(std::time::Duration::from_secs(5), received.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(body["run_id"], "second-run");
    assert_eq!(body["event"]["type"], "tool.result");
    server.abort();
}
