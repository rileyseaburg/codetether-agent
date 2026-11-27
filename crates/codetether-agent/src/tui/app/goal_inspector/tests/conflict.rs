//! Stale confirmations never mutate the journal.
use super::*;
#[tokio::test]
async fn goal_inspector_handles_missing_evidence_and_conflicting_revision() {
    let (mut app, slot, runtime) = fixture::setup().await;
    let id = slot.view().id().to_string();
    open(&mut app, &id).await;
    assert!(
        app.goal_inspector
            .as_ref()
            .unwrap()
            .text
            .contains("original blocker reason is unavailable")
    );
    let panel = app.goal_inspector.as_mut().unwrap();
    panel.goal.as_mut().unwrap().id = "stale-goal".into();
    panel.pending = Some(GoalEditAction::ForceComplete);
    actions::apply(&mut app, &slot, &runtime).await;
    assert!(
        app.goal_inspector
            .as_ref()
            .unwrap()
            .notice
            .contains("Not saved")
    );
    assert_ne!(
        answer_review::read(&id)
            .unwrap()
            .goal
            .unwrap()
            .status
            .as_str(),
        "complete"
    );
    runtime.shutdown().await;
}
