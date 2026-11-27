//! Invalid feedback never resumes a stale or busy session.
use super::*;

#[tokio::test]
async fn goal_inspector_correction_keeps_draft_when_busy_or_stale() {
    let (mut app, mut slot, runtime) = fixture::setup().await;
    let id = slot.view().id().to_string();
    open(&mut app, &id).await;
    app.goal_inspector.as_mut().unwrap().correction = Some("Correction".into());
    let before = slot.borrow().unwrap().history().len();
    app.state.processing = true;
    assert!(correction_save::save(&mut app, &mut slot).await.is_err());
    app.state.processing = false;
    app.goal_inspector
        .as_mut()
        .unwrap()
        .goal
        .as_mut()
        .unwrap()
        .id = "stale".into();
    assert!(correction_save::save(&mut app, &mut slot).await.is_err());
    assert_eq!(slot.borrow().unwrap().history().len(), before);
    assert_eq!(
        app.goal_inspector.as_ref().unwrap().correction.as_deref(),
        Some("Correction")
    );
    open(&mut app, &id).await;
    app.goal_inspector.as_mut().unwrap().correction = Some("   ".into());
    assert!(correction_save::save(&mut app, &mut slot).await.is_err());
    assert_eq!(slot.borrow().unwrap().history().len(), before);
    runtime.shutdown().await;
}
