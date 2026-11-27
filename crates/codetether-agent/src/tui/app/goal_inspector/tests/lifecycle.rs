//! Confirmed actions preserve the objective and use human lifecycle rules.
use super::*;

#[tokio::test]
async fn goal_inspector_confirms_resume_and_human_completion() {
    let (mut app, slot, runtime) = fixture::setup().await;
    let id = slot.view().id().to_string();
    let initial = answer_review::read(&id).unwrap().goal.unwrap();
    open(&mut app, &id).await;
    for (action, status) in [
        (GoalEditAction::Pause, "paused"),
        (GoalEditAction::Resume, "active"),
        (GoalEditAction::ForceComplete, "complete"),
    ] {
        app.goal_inspector.as_mut().unwrap().pending = Some(action);
        actions::apply(&mut app, &slot, &runtime).await;
        let current = answer_review::read(&id).unwrap().goal.unwrap();
        assert_eq!(current.status.as_str(), status);
        assert_eq!(current.id, initial.id);
        assert_eq!(current.objective, initial.objective);
        assert_eq!(current.token_budget, initial.token_budget);
        assert_eq!(current.tokens_used, initial.tokens_used);
    }
    assert!(confirmation::label(Some(GoalEditAction::ForceComplete)).contains("HUMAN OVERRIDE"));
    runtime.shutdown().await;
}

#[test]
fn goal_inspector_old_verdicts_remain_readable() {
    let old = codetether_goal_verification::VerdictRecord::new("g", "blocked", true, "v", "PASS");
    let value = serde_json::to_value(old).unwrap();
    assert!(value.get("evidence").is_none());
    let record: codetether_goal_verification::VerdictRecord =
        serde_json::from_value(value).unwrap();
    assert!(record.evidence.is_none());
}
