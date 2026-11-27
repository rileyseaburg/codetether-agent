//! Review holds are retained even when feedback was successfully saved.
use super::*;

#[tokio::test]
async fn goal_inspector_correction_retains_review_hold_and_avoids_duplicate_feedback() {
    let (mut app, mut slot, runtime) = fixture::setup().await;
    let id = slot.view().id().to_string();
    answer_review::begin(&id, "Confirm? ").await.unwrap();
    open(&mut app, &id).await;
    app.goal_inspector.as_mut().unwrap().correction = Some("Already checked".into());
    let before = slot.borrow().unwrap().history().len();
    for _ in 0..2 {
        let error = correction_save::save(&mut app, &mut slot)
            .await
            .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Feedback saved, but goal not resumed")
        );
        assert!(answer_review::held(&id));
    }
    assert_eq!(slot.borrow().unwrap().history().len(), before + 1);
    assert!(!codetether_goal_command::input::take_pending(&id));
    runtime.shutdown().await;
}
