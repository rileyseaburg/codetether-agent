//! Failed output prevents pre-start cancellation acknowledgment.
use super::{cancellation_cases as cases, cancellation_peer as peer, claim_task};
use codetether_a2a_worker_core::task_timeline::TaskTimeline;
#[tokio::test]
async fn failed_output_prevents_acknowledgment_and_execution() {
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let (server, thread) = peer::start(vec![
        (200, cases::claim().to_string()),
        (200, cases::page()),
    ]);
    let mut timeline = TaskTimeline::new("task", 60);
    timeline
        .output_delivery()
        .track(async { anyhow::bail!("delivery failed") })
        .unwrap();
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
    assert!(
        result
            .err()
            .unwrap()
            .to_string()
            .contains("output delivery failed")
    );
    assert_eq!(thread.join().unwrap().len(), 2);
}
