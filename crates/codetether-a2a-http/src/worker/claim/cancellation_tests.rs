//! Claimed cancellation must resolve before callers receive execution authority.
use super::{cancellation_cases, cancellation_peer, claim_task};
use codetether_a2a_worker_core::task_timeline::TaskTimeline;
use serde_json::json;
#[tokio::test]
async fn pre_start_cancellation_blocks_executor_admission() {
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    for (pages, expected) in cancellation_cases::cases() {
        let mut responses = vec![(200, cancellation_cases::claim().to_string())];
        responses.extend(pages);
        let expected_requests = responses.len();
        let (server, peer) = cancellation_peer::start(responses);
        let mut timeline = TaskTimeline::new("task", 60);
        let result = claim_task(
            &client,
            &server,
            &None,
            "worker",
            "agent",
            "task",
            &mut timeline,
        )
        .await;
        assert_eq!(
            match result {
                Ok(Some(_)) => 1,
                Ok(None) => 0,
                Err(_) => -1,
            },
            expected
        );
        let requests = peer.join().unwrap();
        assert_eq!(requests.len(), expected_requests);
        assert!(requests[1].starts_with("GET /v1/worker/runs "));
        if requests.len() == 3 {
            assert!(requests[2].starts_with("POST /v1/worker/tasks/cancellation-ack "));
            let body: serde_json::Value =
                serde_json::from_str(requests[2].split("\r\n\r\n").nth(1).unwrap()).unwrap();
            assert_eq!(
                body,
                json!({"task_id":"task","run_id":"run","cancellation_id":"cancel"})
            );
        }
    }
}
