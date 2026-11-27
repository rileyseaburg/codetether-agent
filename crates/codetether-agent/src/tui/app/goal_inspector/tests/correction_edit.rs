//! Draft editing is literal and refresh does not discard a correction.
use super::*;

#[tokio::test]
async fn goal_inspector_correction_refresh_and_escape_preserve_goal() {
    let (mut app, mut slot, runtime) = fixture::setup().await;
    let id = slot.view().id().to_string();
    open(&mut app, &id).await;
    let initial = answer_review::read(&id).unwrap().goal.unwrap();
    app.goal_inspector.as_mut().unwrap().correction = Some(String::new());
    assert!(paste(&mut app, "r\np\nc\nthis is text, not commands"));
    handle(
        &mut app,
        &mut slot,
        &runtime,
        KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE),
    )
    .await;
    assert!(
        app.goal_inspector
            .as_ref()
            .unwrap()
            .correction
            .as_deref()
            .unwrap()
            .contains("not commands")
    );
    handle(
        &mut app,
        &mut slot,
        &runtime,
        KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
    )
    .await;
    assert!(app.goal_inspector.as_ref().unwrap().correction.is_none());
    assert_eq!(
        answer_review::read(&id)
            .unwrap()
            .goal
            .unwrap()
            .last_updated_at,
        initial.last_updated_at
    );
    assert!(!codetether_goal_command::input::take_pending(&id));
    runtime.shutdown().await;
}
