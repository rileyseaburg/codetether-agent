//! Acknowledgment uses the configured endpoint and never copies error bodies.
use super::{Request, acknowledge, tests::row};
use crate::worker::completion::ReleaseTarget;
#[tokio::test]
async fn sends_bound_payload_and_rejects_conflict_without_leaking_body() {
    let (server, peer) = super::test_peer::start();
    let request = Request::from_run(&row(), "task", "run", 2)
        .unwrap()
        .unwrap();
    let token = Some("synthetic-token".into());
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .unwrap();
    let error = acknowledge(
        ReleaseTarget {
            client: &client,
            server: &server,
            token: &token,
            worker_id: "worker",
        },
        &request,
    )
    .await
    .unwrap_err();
    let sent = peer.join().unwrap();
    assert!(sent.starts_with("POST /v1/worker/tasks/cancellation-ack HTTP/1.1"));
    assert!(
        sent.to_ascii_lowercase()
            .contains("authorization: bearer synthetic-token")
    );
    let payload: serde_json::Value =
        serde_json::from_str(sent.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(payload, request.payload());
    assert!(error.to_string().contains("409"));
    assert!(!error.to_string().contains("sensitive-key"));
}
