//! Verify claim identity reaches the progress snapshots used by heartbeats.
use codetether_a2a_worker_core::task_timeline::TaskTimeline;

#[tokio::test]
async fn claimed_run_survives_progress_refreshes() {
    let mut timeline = TaskTimeline::new("task", 60);
    timeline.set_run_id(Some("run".into()));
    timeline.sync_progress().await;
    let handle = timeline.progress_handle();
    let snapshot = handle.lock().await.clone();
    assert_eq!(snapshot.run_id.as_deref(), Some("run"));
    assert_eq!(snapshot.next_heartbeat_sequence(), Some(1));
    timeline.sync_progress().await;
    let refreshed = handle.lock().await.clone();
    assert_eq!(refreshed.next_heartbeat_sequence(), Some(2));
    assert_eq!(snapshot.next_heartbeat_sequence(), Some(3));
    timeline.clear_progress().await;
    assert!(handle.lock().await.run_id.is_none());
}
