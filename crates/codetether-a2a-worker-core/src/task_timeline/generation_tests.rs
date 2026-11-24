//! Reused timelines must never carry an earlier claim's cancellation fence.
use super::TaskTimeline;

#[tokio::test]
async fn claim_generation_is_synced_and_cleared() {
    let mut timeline = TaskTimeline::new("task", 60);
    timeline.set_run_generation(Some("run".into()), Some(2));
    timeline.sync_progress().await;
    let progress = timeline.progress_handle();
    assert_eq!(progress.lock().await.resume_attempt, Some(2));
    timeline.set_run_id(Some("next-run".into()));
    timeline.sync_progress().await;
    assert_eq!(progress.lock().await.resume_attempt, None);
    timeline.set_run_generation(Some("next-run".into()), Some(0));
    timeline.sync_progress().await;
    assert_eq!(progress.lock().await.resume_attempt, Some(0));
    timeline.clear_progress().await;
    assert_eq!(progress.lock().await.run_id, None);
    assert_eq!(progress.lock().await.resume_attempt, None);
}

#[test]
fn absent_identity_does_not_invent_generation() {
    let mut timeline = TaskTimeline::new("task", 60);
    timeline.set_run_generation(None, Some(2));
    assert_eq!(timeline.resume_attempt(), None);
    timeline.set_run_generation(Some("legacy".into()), None);
    assert_eq!(timeline.resume_attempt(), None);
}
