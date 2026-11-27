//! Driver cancellation, drift and coalescing boundaries under paused time.
use codetether_review_progress::{Id, ProgressError, ProgressHub, ReviewStage, Update};
use std::time::Duration;
use tokio::sync::broadcast::error::TryRecvError;

#[tokio::test(start_paused = true)]
async fn delayed_ticks_coalesce_and_hub_drop_closes_stream() {
    let hub = ProgressHub::new(1, 8).unwrap();
    let id = Id::new("review").unwrap();
    hub.admit(id.clone(), Id::new("task").unwrap()).unwrap();
    let staged = hub
        .publish(&id, Update::stage(ReviewStage::Snapshot))
        .unwrap();
    let mut receiver = hub.subscribe();
    let _driver = hub.start_heartbeats(Duration::from_secs(5)).unwrap();
    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_secs(4)).await;
    tokio::task::yield_now().await;
    assert!(matches!(receiver.try_recv(), Err(TryRecvError::Empty)));
    tokio::time::advance(Duration::from_secs(36)).await;
    tokio::task::yield_now().await;
    let beat = receiver.try_recv().unwrap();
    assert_eq!(beat.stage_started_at_ms, staged.stage_started_at_ms);
    assert_eq!(beat.stage_elapsed_ms, 40_000);
    assert!(matches!(receiver.try_recv(), Err(TryRecvError::Empty)));
    drop(hub);
    tokio::time::advance(Duration::from_secs(5)).await;
    tokio::task::yield_now().await;
    assert!(matches!(receiver.try_recv(), Err(TryRecvError::Closed)));
}

#[test]
fn heartbeat_driver_requires_a_runtime() {
    let hub = ProgressHub::new(1, 2).unwrap();
    assert!(matches!(
        hub.start_heartbeats(Duration::from_secs(1)),
        Err(ProgressError::RuntimeUnavailable)
    ));
}
