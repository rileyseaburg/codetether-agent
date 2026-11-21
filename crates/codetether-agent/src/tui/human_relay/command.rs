//! Slash command `/human-relay` (`/hr`) to activate Human Relay in the TUI.

use crate::{
    session::Session,
    tui::{
        app::state::App,
        chat::message::{ChatMessage, MessageType},
    },
};

/// Handle `/human-relay [alias]` by switching the session model to `human-relay/*`.
///
/// # Arguments
/// * `app` — Mutable TUI application state.
/// * `session` — Active conversation session.
/// * `prompt` — Raw slash-command text.
///
/// # Returns
/// `true` when `/human-relay` or `/hr` consumed the command.
pub async fn run(app: &mut App, session: &mut Session, prompt: &str) -> bool {
    let trimmed = prompt.trim();
    let rest = codetether_slash_command::command_with_optional_args(trimmed, "/human-relay")
        .or_else(|| codetether_slash_command::command_with_optional_args(trimmed, "/hr"));
    let Some(rest) = rest else {
        return false;
    };
    let target = match rest.trim() {
        "" => "human-relay/human-relay".to_string(),
        m if m.starts_with("human-relay/") => m.to_string(),
        m => format!("human-relay/{m}"),
    };
    session.metadata.model = Some(target.clone());
    let _ = session.save().await;
    let msg = format!(
        "Switched model to {target}. Send any prompt to auto-copy & paste via ChatGPT / Web AI."
    );
    app.state.status = msg.clone();
    app.state
        .messages
        .push(ChatMessage::new(MessageType::System, msg));
    app.state.chat_viewport.scroll_to_bottom();
    app.state.composer.input.clear();
    app.state.composer.cursor = 0;
    true
}
