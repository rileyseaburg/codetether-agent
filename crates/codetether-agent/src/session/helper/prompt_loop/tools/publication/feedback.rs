//! Preserve interactive corrections as pinned human input, beside the tool result.
use crate::provider::{ContentPart, Message, Role};
use crate::session::Session;
use codetether_context_policy::pages::PageKind;
#[path = "question_hold.rs"]
mod question_hold;
pub(super) use question_hold::hold_question;

pub(super) fn append(session: &mut Session, call_id: &str, feedback: String) {
    append_human(
        session,
        format!("Feedback on denied tool call {call_id}:\n{feedback}"),
    );
}

pub(super) fn append_question(session: &mut Session, reply: codetether_question::runtime::Reply) {
    session.add_message(Message {
        role: Role::Assistant,
        content: vec![ContentPart::Text {
            text: format!("Question presented to the user:\n{}", reply.questions),
        }],
    });
    pin_last(session);
    append_human(session, reply.answers);
}

fn append_human(session: &mut Session, feedback: String) {
    session.add_human_message(Message {
        role: Role::User,
        content: vec![ContentPart::Text { text: feedback }],
    });
    pin_last(session);
}

fn pin_last(session: &mut Session) {
    if let Some(page) = session.pages.last_mut() {
        *page = PageKind::Constraint;
    }
}
#[cfg(test)]
#[path = "feedback_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "question_feedback_tests.rs"]
mod question_tests;

#[cfg(test)]
#[path = "question_authority_tests.rs"]
mod authority_tests;
