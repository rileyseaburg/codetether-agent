//! Persist a human correction as user input before resuming.
use crate::{
    provider::{ContentPart, Message, Role},
    tui::app::session_runtime::SessionSlot,
};
pub(super) async fn save(slot: &mut SessionSlot, message: String) -> anyhow::Result<()> {
    let session = slot
        .borrow_mut()
        .ok_or_else(|| anyhow::anyhow!("Session is busy; correction retained"))?;
    if !session.history().last().is_some_and(|last| {
        last.role == Role::User
            && last
                .content
                .iter()
                .any(|part| matches!(part, ContentPart::Text { text } if text == &message))
    }) {
        session.add_message(Message {
            role: Role::User,
            content: vec![ContentPart::Text { text: message }],
        });
    }
    session.save().await?;
    Ok(())
}
