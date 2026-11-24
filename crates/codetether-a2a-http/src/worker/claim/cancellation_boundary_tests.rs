//! Unknown claims never invent generations or accept foreign ownership.
use super::{cancellation_cases as cases, cancellation_peer as peer, claim_task};
use codetether_a2a_worker_core::task_timeline::TaskTimeline;
#[tokio::test]
async fn preserves_legacy_claims_and_rejects_foreign_identity() {
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    for (field, value, accepted) in [
        ("resume_attempt", serde_json::Value::Null, true),
        ("task_id", "other".into(), false),
        ("worker_id", "other".into(), false),
    ] {
        let mut claim = cases::claim();
        claim[field] = value;
        let (server, thread) = peer::start(vec![(200, claim.to_string())]);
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
        assert_eq!(result.is_ok_and(|v| v.is_some()), accepted);
        assert_eq!(thread.join().unwrap().len(), 1);
    }
}
