//! Heartbeat cadence uses Tokio time and never resurrects terminal reviews.
use codetether_review_progress::{Id, ProgressHub, ReviewStage, Update};
use std::time::Duration;

#[tokio::test(start_paused = true)]
async fn heartbeat_is_bounded_and_stops_on_terminal_or_drop() {
    let hub = ProgressHub::new(1, 16).unwrap();
    let id = Id::new("review").unwrap();
    hub.admit(id.clone(), Id::new("task").unwrap()).unwrap();
    assert!(hub.start_heartbeats(Duration::from_secs(6)).is_err());
    assert!(hub.start_heartbeats(Duration::ZERO).is_err());
    let driver = hub.start_heartbeats(Duration::from_secs(5)).unwrap();
    assert!(hub.start_heartbeats(Duration::from_secs(5)).is_err());
    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_secs(5)).await;
    tokio::task::yield_now().await;
    let beat = hub.latest(&id).unwrap();
    assert_eq!(beat.sequence, 2);
    assert!(beat.heartbeat);
    assert_eq!(beat.elapsed_ms, 5000);
    assert_eq!(beat.stage_elapsed_ms, 5000);
    let end = hub
        .publish(&id, Update::stage(ReviewStage::Passed))
        .unwrap();
    tokio::time::advance(Duration::from_secs(10)).await;
    tokio::task::yield_now().await;
    assert_eq!(hub.latest(&id).unwrap(), end);
    drop(driver);
    hub.release(&id).unwrap();
    let other = Id::new("other").unwrap();
    hub.admit(other.clone(), Id::new("task").unwrap()).unwrap();
    tokio::time::advance(Duration::from_secs(10)).await;
    tokio::task::yield_now().await;
    assert_eq!(hub.latest(&other).unwrap().sequence, 1);
    assert!(hub.start_heartbeats(Duration::from_secs(1)).is_ok());
}
