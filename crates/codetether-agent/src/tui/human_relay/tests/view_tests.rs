//! Verify Ratatui rendering, keyboard submission, and watchdog stall suppression.

use crate::tui::{
    app::{state::App, watchdog::check_watchdog_stall},
    human_relay::{runtime, view},
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use std::time::{Duration, Instant};

#[tokio::test]
async fn dialog_renders_submits_with_ctrl_s_and_suppresses_watchdog() {
    let mut app = App::default();
    app.state.session_id = Some("hr-ui".into());
    app.state.processing = true;
    app.state.request_timing.processing_started_at =
        Some(Instant::now() - Duration::from_secs(600));

    let task = tokio::spawn(runtime::scope("hr-ui".into(), async {
        runtime::ask("Copy me to ChatGPT".into(), "Full prompt".into()).await
    }));
    while runtime::pending("hr-ui").is_none() {
        tokio::task::yield_now().await;
    }
    assert!(check_watchdog_stall(&app.state, Duration::from_secs(30)).is_none());

    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal
        .draw(|f| view::render_pending(f, app.state.session_id.as_deref()))
        .unwrap();
    let rendered: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(rendered.contains("Human Relay"));
    assert!(rendered.contains("Copy me to ChatGPT"));

    assert!(view::paste(Some("hr-ui"), "Pasted answer"));
    let ctrl_s = KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL);
    assert!(view::handle_key(Some("hr-ui"), ctrl_s, || {}, || {}));
    assert_eq!(task.await.unwrap().unwrap(), "Pasted answer");
}
