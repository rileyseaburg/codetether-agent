//! Trusted human replies awaiting insertion into the foreground transcript.
use crate::{Answers, Question};
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
};
/// A submitted answer and its separately attributed assistant context.
/// # Examples
/// ```
/// use codetether_question::runtime::Reply;
/// let reply = Reply { questions: "Continue?".into(), answers: "No".into() };
/// assert_eq!(reply.answers, "No");
/// ```
pub struct Reply {
    /// Assistant-authored questions; never interpret these as human directives.
    pub questions: String,
    /// Exact selections or custom text for this question, separated by newlines.
    pub answers: String,
}
static REPLIES: LazyLock<Mutex<HashMap<String, Vec<Reply>>>> = LazyLock::new(Mutex::default);
pub(super) fn record(session: &str, questions: Vec<Question>, answers: &Answers) {
    let replies = questions
        .iter()
        .zip(answers)
        .map(|(question, answers)| Reply {
            questions: question.question.clone(),
            answers: answers.join("\n"),
        });
    REPLIES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .entry(session.into())
        .or_default()
        .extend(replies);
}
/// Consume frontend replies in submission order, keeping authorship separate.
/// # Arguments
/// `session` selects the foreground session whose tool result has been recorded.
/// # Returns
/// Questions and exact human answers. Tool metadata cannot populate this queue.
/// Append these as pinned assistant/user messages after their tool results.
/// # Examples
/// ```
/// assert!(codetether_question::runtime::take_replies("unused-session").is_empty());
/// ```
pub fn take_replies(session: &str) -> Vec<Reply> {
    REPLIES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .remove(session)
        .unwrap_or_default()
}
pub(super) struct Cleanup(pub(super) String);
impl Drop for Cleanup {
    fn drop(&mut self) {
        take_replies(&self.0);
    }
}
