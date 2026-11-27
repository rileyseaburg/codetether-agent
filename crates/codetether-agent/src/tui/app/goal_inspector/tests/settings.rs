//! Settings entry remains read-only and available with a checked-out session.
use super::*;
use crate::tui::app::state::App;
use crate::tui::models::ViewMode;

#[tokio::test]
async fn goal_inspector_settings_opens_while_busy_without_mutation() {
    let (mut app, mut slot, runtime) = fixture::setup().await;
    let id = slot.view().id().to_string();
    let log = TaskLog::for_session(&id).unwrap();
    let before = log.read_all().await.unwrap().len();
    app.state.view.mode = ViewMode::Settings;
    app.state.settings_panel.selected = 0;
    app.state.processing = true;
    let session = slot.take_for_prompt().unwrap();
    for code in [KeyCode::Enter, KeyCode::Esc] {
        assert!(
            handle(
                &mut app,
                &mut slot,
                &runtime,
                KeyEvent::new(code, KeyModifiers::NONE)
            )
            .await
        );
        if code == KeyCode::Enter {
            assert_eq!(app.goal_inspector.as_ref().unwrap().session, id);
        }
    }
    assert!(app.goal_inspector.is_none());
    assert_eq!(app.state.view.mode, ViewMode::Settings);
    assert_eq!(log.read_all().await.unwrap().len(), before);
    slot.restore(session);
    crate::tui::app::settings::toggle_selected_setting(&mut app, slot.borrow_mut().unwrap()).await;
    assert_eq!(app.goal_inspector.as_ref().unwrap().session, id);
    assert_eq!(log.read_all().await.unwrap().len(), before);
    runtime.shutdown().await;
}

#[test]
fn goal_inspector_settings_does_not_intercept_other_rows() {
    let mut app = App::default();
    app.state.view.mode = ViewMode::Settings;
    app.state.settings_panel.selected = 1;
    assert!(!opening::requested(
        &app,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
    ));
}
