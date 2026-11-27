//! Stage dwell times use exclusive monotonic intervals and fixed metric keys.
use codetether_review_progress::{Id, ProgressHub, ReviewStage as S, Update};
use std::time::Duration;

#[tokio::test(start_paused = true)]
async fn timings_are_monotonic_and_low_cardinality() {
    let hub = ProgressHub::new(1, 16).unwrap();
    let id = Id::new("private-review-id").unwrap();
    let first = hub
        .admit(id.clone(), Id::new("private-task-id").unwrap())
        .unwrap();
    for (index, next) in [
        S::Queued,
        S::Snapshot,
        S::ProviderResolution,
        S::ReviewStarted,
        S::ToolStarted,
        S::RequirementResult,
        S::Finalizing,
        S::Passed,
    ]
    .into_iter()
    .enumerate()
    {
        tokio::time::advance(Duration::from_secs(index as u64 + 1)).await;
        hub.publish(&id, Update::stage(next)).unwrap();
    }
    let last = hub.latest(&id).unwrap();
    assert_eq!(last.elapsed_ms, 36_000);
    assert!(last.emitted_at_ms >= first.emitted_at_ms);
    let metrics = serde_json::to_value(hub.timings(&id).unwrap()).unwrap();
    for (key, value) in [
        "admission_ms",
        "queue_ms",
        "snapshot_ms",
        "provider_ms",
        "model_ms",
        "tool_ms",
        "receipt_ms",
        "finalize_ms",
    ]
    .into_iter()
    .zip(1..=8)
    {
        assert_eq!(metrics[key], value * 1000);
    }
    assert!(!metrics.to_string().contains("private"));
}
