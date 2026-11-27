//! Reject stale confirmation before using the human-authorized journal API.
use crate::tui::app::session_runtime::SessionSlot;
use codetether_goal_core::GoalEdit;

pub(super) async fn save(slot: &SessionSlot, id: &str, request: GoalEdit) -> anyhow::Result<()> {
    validate(slot, id, &request)?;
    crate::session::tasks::control::update_user(id, request).await?;
    Ok(())
}

pub(super) fn validate(slot: &SessionSlot, id: &str, request: &GoalEdit) -> anyhow::Result<()> {
    anyhow::ensure!(
        slot.view().id() == id,
        "Session changed; reopen the inspector"
    );
    let current = crate::session::tasks::runtime::answer_review::read(id)?.goal;
    anyhow::ensure!(
        current.is_some_and(|g| g.id == request.goal_id && g.last_updated_at == request.updated_at),
        "Goal changed; refresh before confirming"
    );
    Ok(())
}
