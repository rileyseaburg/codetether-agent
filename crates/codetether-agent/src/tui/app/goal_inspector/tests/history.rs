//! Evidence is scoped to the current goal and rendered as historical claims.
use super::*;
use codetether_goal_verification::VerdictRecord;

#[tokio::test]
async fn goal_inspector_shows_persisted_evidence_without_mutating_goal() {
    let (mut app, slot, runtime) = fixture::setup().await;
    let id = slot.view().id().to_string();
    let goal = answer_review::read(&id).unwrap().goal.unwrap();
    let mut record = VerdictRecord::new(&goal.id, "blocked", true, "fixture", "PASS");
    record.evidence = Some("Awaiting host re-enrollment".into());
    let path = codetether_native_goal_tools::verdict_log::path(&id).unwrap();
    codetether_goal_verification::journal::append(&path, &record)
        .await
        .unwrap();
    let other = VerdictRecord::new("other-goal", "blocked", false, "fixture", "unrelated");
    codetether_goal_verification::journal::append(&path, &other)
        .await
        .unwrap();
    open(&mut app, &id).await;
    let text = &app.goal_inspector.as_ref().unwrap().text;
    assert!(text.contains("Awaiting host re-enrollment"));
    assert!(text.contains("worker claim"));
    assert!(text.contains("not proof of a current blocker"));
    assert!(!text.contains("unrelated"));
    assert_eq!(
        answer_review::read(&id)
            .unwrap()
            .goal
            .unwrap()
            .last_updated_at,
        goal.last_updated_at
    );
    runtime.shutdown().await;
}

#[test]
fn goal_inspector_plain_controls_do_not_claim_verifier_completion() {
    assert!(confirmation::label(None).contains("human override"));
}
