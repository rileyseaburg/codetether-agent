//! Scope a tool-free greeting to the first human turn in an idle session.
use super::ProviderStepState;
use crate::provider::{ContentPart, Role};
use crate::session::{Session, tasks};

pub(crate) fn eligible(session: &Session, text: &str) -> bool {
    matches!(session.agent.as_str(), "build" | "chat" | "default")
        && codetether_provider_core::Message::is_greeting_text(text)
        && session.commands.pending().is_empty()
        && no_tasks(session)
}

pub(crate) fn no_tasks(session: &Session) -> bool {
    tasks::TaskLog::for_session(&session.id)
        .and_then(|log| tasks::state_cache::load(&log))
        .is_ok_and(|state| {
            state.goal.is_none()
                && state.goal_owner.is_none()
                && state.answer_review.is_none()
                && state.tasks.is_empty()
                && state.reviews.is_empty()
                && state.review_errors.is_empty()
        })
}

pub(crate) fn current(session: &Session) -> bool {
    let [message] = &session.messages[..] else {
        return false;
    };
    message.role == Role::User
        && matches!(message.content.as_slice(), [ContentPart::Text { text }] if eligible(session, text))
}

pub(crate) fn state(provider: &str, model: &str) -> ProviderStepState {
    ProviderStepState {
        tool_registry: std::sync::Arc::new(crate::tool::ToolRegistry::new()),
        tool_definitions: Vec::new(),
        advertised_tool_definitions: Vec::new(),
        model_supports_tools: codetether_request_preparation::model_supports_tools(provider, model),
        temperature: codetether_provider_policy::temperature_for(model),
        system_prompt: String::from(
            "You are CodeTether. Reply briefly and naturally to the greeting. Do not use tools.",
        ),
    }
}
