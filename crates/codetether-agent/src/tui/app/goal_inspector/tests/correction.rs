//! Human feedback is persisted before resumption and does not change requirements.
use super::*;
use codetether_goal_core::GoalStatus;

#[tokio::test]
async fn goal_inspector_correction_persists_feedback_and_resumes() {
    let (mut app, mut slot, runtime) = fixture::setup().await;
    let id = slot.view().id().to_string();
    crate::session::tasks::runtime::set_status(&id, GoalStatus::Blocked)
        .await
        .unwrap();
    let before = answer_review::read(&id).unwrap().goal.unwrap();
    open(&mut app, &id).await;
    handle(
        &mut app,
        &mut slot,
        &runtime,
        KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
    )
    .await;
    assert!(paste(
        &mut app,
        "The credentials are already configured.\nRetry the local check."
    ));
    handle(
        &mut app,
        &mut slot,
        &runtime,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .await;
    assert!(app.goal_inspector.is_none());
    let after = answer_review::read(&id).unwrap().goal.unwrap();
    assert_eq!(after.status, GoalStatus::Active);
    assert_eq!(after.id, before.id);
    assert_eq!(after.objective, before.objective);
    assert_eq!(after.success_criteria, before.success_criteria);
    assert_eq!(after.token_budget, before.token_budget);
    let session = crate::session::Session::load(&id).await.unwrap();
    let message = session.history().last().unwrap();
    assert_eq!(message.role, crate::provider::Role::User);
    assert!(
        matches!(&message.content[0], crate::provider::ContentPart::Text { text } if text.contains("credentials are already configured"))
    );
    assert!(codetether_goal_command::input::take_pending(&id));
    runtime.shutdown().await;
}
