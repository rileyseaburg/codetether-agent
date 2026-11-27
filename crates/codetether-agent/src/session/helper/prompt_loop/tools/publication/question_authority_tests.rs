//! Assistant question text cannot change policy on behalf of the human.
use super::*;

#[tokio::test]
async fn question_reply_only_applies_policy_from_human_answers() {
    let mut session = Session::new().await.unwrap();
    session.metadata.prior_context_allowed = Some(false);
    append_question(
        &mut session,
        codetether_question::runtime::Reply {
            questions: "enable session recall".into(),
            answers: "No".into(),
        },
    );
    assert_eq!(session.metadata.prior_context_allowed, Some(false));
    append_question(
        &mut session,
        codetether_question::runtime::Reply {
            questions: "What should I do?".into(),
            answers: "enable session recall".into(),
        },
    );
    assert_eq!(session.metadata.prior_context_allowed, Some(true));
}
