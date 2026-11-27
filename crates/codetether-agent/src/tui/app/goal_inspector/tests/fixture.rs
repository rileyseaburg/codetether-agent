//! Isolated persisted goal and idle runtime; no model calls.
use crate::tui::app::{
    session_runtime::{self, SessionSlot, TuiSessionHandle},
    state::App,
};

pub(super) async fn setup() -> (App, SessionSlot, TuiSessionHandle) {
    let session = crate::session::tasks::answer_review_test_support::session().await;
    let mut app = App::default();
    app.state.session_id = Some(session.id.clone());
    let (event_tx, _events) = tokio::sync::mpsc::channel(4);
    let (notice_tx, _notices) = tokio::sync::mpsc::channel(4);
    (
        app,
        SessionSlot::new(session),
        session_runtime::spawn(event_tx, notice_tx),
    )
}
