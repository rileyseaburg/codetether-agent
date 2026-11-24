//! Discovery preserves independent claim identity across authenticated pages.
use super::{discover, discovery_peer, tests::row};
use crate::worker::completion::ReleaseTarget;
pub(super) async fn read(
    pages: Vec<(u16, String)>,
) -> (anyhow::Result<Option<super::Request>>, Vec<String>) {
    let (server, peer) = discovery_peer::start(pages);
    let client = reqwest::Client::new();
    let token = Some("test-token".into());
    let result = discover(
        ReleaseTarget {
            client: &client,
            server: &server,
            token: &token,
            worker_id: "worker",
        },
        "task",
        "run",
        2,
    )
    .await;
    (result, peer.join().unwrap())
}
#[tokio::test]
async fn finds_bound_request_on_later_page() {
    let first = serde_json::json!({"runs":[{"task_id":"other"}],"next_cursor":"other &value"});
    let second = serde_json::json!({"runs":[row()],"next_cursor":null});
    let (result, sent) = read(vec![(200, first.to_string()), (200, second.to_string())]).await;
    assert_eq!(result.unwrap().unwrap().resume_attempt(), 2);
    assert!(sent[0].starts_with("GET /v1/worker/runs HTTP/1.1"));
    assert!(sent[1].starts_with("GET /v1/worker/runs?after=other+%26value HTTP/1.1"));
    assert!(sent.iter().all(|s| {
        s.to_lowercase()
            .contains("authorization: bearer test-token")
    }));
}
