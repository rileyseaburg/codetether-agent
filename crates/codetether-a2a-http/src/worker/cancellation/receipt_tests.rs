//! A 200 response must contain a bounded receipt for the cancelled execution.
use super::{Request, acknowledge, test_peer, tests::row};
use crate::worker::completion::ReleaseTarget;
#[tokio::test]
async fn accepts_only_matching_cancelled_receipts() {
    let request = Request::from_run(&row(), "task", "run", 2)
        .unwrap()
        .unwrap();
    let valid = serde_json::json!({"task_id":"task","run_id":"run","status":"cancelled"});
    let mut cases = vec![(valid.to_string(), true)];
    for (field, value) in [
        ("task_id", "other"),
        ("run_id", "other"),
        ("status", "running"),
    ] {
        let mut invalid = valid.clone();
        invalid[field] = value.into();
        cases.push((invalid.to_string(), false));
    }
    for body in ["{}", "[]", "null", "sensitive-key", ""] {
        cases.push((body.into(), false));
    }
    cases.push((" ".repeat(16 * 1024 + 1) + &valid.to_string(), false));
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    for (body, accepted) in cases {
        let (server, peer) = test_peer::respond("200 OK", body);
        let result = acknowledge(
            ReleaseTarget {
                client: &client,
                server: &server,
                token: &None,
                worker_id: "worker",
            },
            &request,
        )
        .await;
        peer.join().unwrap();
        assert_eq!(result.is_ok(), accepted);
        if let Err(error) = result {
            assert!(!error.to_string().contains("sensitive-key"));
        }
    }
}
