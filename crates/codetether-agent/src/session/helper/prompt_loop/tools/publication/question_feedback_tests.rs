//! Question answers remain exact human sources after eviction and restart.
use super::*;

#[tokio::test]
async fn question_reply_survives_cold_reload_as_pinned_human_input() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("question.json");
    let mut session = Session::new().await.unwrap();
    session.add_message(Message {
        role: Role::Tool,
        content: vec![ContentPart::ToolResult {
            tool_call_id: "question-call".into(),
            content: "question completed".into(),
        }],
    });
    let reply = "Instead of asking if you can run it, explain why and what changes you expect.";
    let question = "May I run the scoped Terraform plan?";
    append_question(
        &mut session,
        codetether_question::runtime::Reply {
            questions: question.into(),
            answers: reply.into(),
        },
    );
    for _ in 0..8 {
        session.add_message(Message {
            role: Role::Assistant,
            content: vec![ContentPart::Text {
                text: "Later investigation".into(),
            }],
        });
    }
    crate::session::store::save(&session, &path).await.unwrap();
    let loaded = crate::session::store::load(&path, 2).await.unwrap().session;
    let constraints = crate::session::store::constraints::prefix(&loaded);
    let source = constraints
        .iter()
        .find(|source| source.source_turn == 2)
        .unwrap();
    assert_eq!(source.source_role, Role::User);
    assert!(source.text.contains(reply));
    assert!(source.has_valid_hash());
    let context = constraints
        .iter()
        .find(|source| source.source_turn == 1)
        .unwrap();
    assert_eq!(context.source_role, Role::Assistant);
    assert!(context.text.contains(question));
    assert!(context.has_valid_hash());
}
