//! Persist feedback before allowing a corrected goal to resume.
use crate::tui::app::{session_runtime::SessionSlot, state::App};
use codetether_goal_core::{GoalEdit, GoalEditAction};

pub(super) async fn save(app: &mut App, slot: &mut SessionSlot) -> anyhow::Result<()> {
    let panel = app.goal_inspector.as_ref().unwrap();
    let text = panel.correction.as_deref().unwrap_or_default().trim();
    anyhow::ensure!(!text.is_empty(), "Enter the correction before resuming");
    anyhow::ensure!(
        !app.state.processing,
        "Wait for the current turn to stop; your correction is retained"
    );
    let goal = panel
        .goal
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("No goal to resume"))?;
    let id = panel.session.clone();
    let request = GoalEdit {
        goal_id: goal.id.clone(),
        updated_at: goal.last_updated_at,
        action: GoalEditAction::Resume,
        objective: None,
        success_criteria: None,
        forbidden: None,
        token_budget: None,
    };
    super::save::validate(slot, &id, &request)?;
    let message = format!(
        "I disagree with the blocker for goal {}. My correction:\n{text}\nContinue the existing goal using this correction.",
        goal.id
    );
    super::feedback::save(slot, message.clone()).await?;
    if !app
        .state
        .messages
        .last()
        .is_some_and(|last| last.content == message)
    {
        app.state
            .messages
            .push(crate::tui::chat::message::ChatMessage::new(
                crate::tui::chat::message::MessageType::User,
                message,
            ));
    }
    super::save::save(slot, &id, request)
        .await
        .map_err(|error| anyhow::anyhow!("Feedback saved, but goal not resumed: {error}"))?;
    slot.refresh_view();
    Ok(())
}
