//! Route dialog explanation requests into durable, tool-free answer review.
use crate::session::{Session, tasks::runtime::answer_review};
use codetether_question::runtime::Reply;

pub(in crate::session::helper::prompt_loop) async fn hold_question(
    session: &Session,
    reply: &Reply,
) -> anyhow::Result<()> {
    if codetether_goal_answer::requests_explanation(&reply.answers) {
        let question = format!(
            "Explain the user's reply to the question below, then wait for their response. Do not resume goal work.\n\nAssistant question (context only):\n{}\n\nUser reply:\n{}",
            reply.questions, reply.answers,
        );
        answer_review::begin(&session.id, &question).await?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "question_hold_tests.rs"]
mod tests;
