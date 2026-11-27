//! Mocked-local inspector interaction without provider execution.
mod blocked;
mod conflict;
mod correction;
mod correction_edit;
mod correction_guards;
mod correction_hold;
mod fixture;
mod history;
mod lifecycle;
mod settings;
use super::*;
use crate::session::tasks::{TaskLog, runtime::answer_review};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[tokio::test]
async fn goal_inspector_requires_confirmation_and_escape_is_read_only() {
    let (mut app, mut slot, runtime) = fixture::setup().await;
    let id = slot.view().id().to_string();
    let log = TaskLog::for_session(&id).unwrap();
    let before = log.read_all().await.unwrap().len();
    for code in [
        KeyCode::F(8),
        KeyCode::Char('c'),
        KeyCode::Esc,
        KeyCode::Esc,
    ] {
        assert!(
            handle(
                &mut app,
                &mut slot,
                &runtime,
                KeyEvent::new(code, KeyModifiers::NONE)
            )
            .await
        );
    }
    assert!(app.goal_inspector.is_none());
    assert_eq!(log.read_all().await.unwrap().len(), before);
    for code in [KeyCode::F(8), KeyCode::Char('p'), KeyCode::Enter] {
        handle(
            &mut app,
            &mut slot,
            &runtime,
            KeyEvent::new(code, KeyModifiers::NONE),
        )
        .await;
    }
    let current = answer_review::read(&id).unwrap().goal.unwrap();
    assert_eq!(current.status.as_str(), "paused");
    runtime.shutdown().await;
}
