//! Blocked state is visible after a transition or session reload without stealing focus.
use super::*;
use codetether_goal_core::GoalStatus;

#[tokio::test]
async fn goal_inspector_blocked_notification_deduplicates_and_rearms() {
    let (mut app, slot, runtime) = fixture::setup().await;
    let id = slot.view().id();
    let mut goal = answer_review::read(id).unwrap().goal.unwrap();
    goal.status = GoalStatus::Blocked;
    assert!(app.blocked_goals.observe(id, Some(&goal)));
    assert!(!app.blocked_goals.observe(id, Some(&goal)));
    assert!(app.goal_inspector.is_none());
    goal.status = GoalStatus::Active;
    assert!(!app.blocked_goals.observe(id, Some(&goal)));
    assert!(app.blocked_goals.notice.is_none());
    goal.status = GoalStatus::Blocked;
    assert!(app.blocked_goals.observe(id, Some(&goal)));
    assert!(app.blocked_goals.observe("another-session", Some(&goal)));
    assert!(!app.blocked_goals.observe(id, None));
    assert!(app.blocked_goals.notice.is_none());
    crate::session::tasks::runtime::set_status(id, GoalStatus::Blocked)
        .await
        .unwrap();
    poll(&mut app).await;
    assert!(app.state.status.contains("Goal blocked"));
    assert!(app.blocked_goals.notice.is_some());
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 20)).unwrap();
    terminal.draw(|frame| render(frame, &app)).unwrap();
    let rendered: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(rendered.contains("Goal blocked"));
    assert!(rendered.contains("F8"));
    runtime.shutdown().await;
}
