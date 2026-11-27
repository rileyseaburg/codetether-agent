//! The real question tool supplies a trusted human reply, not just tool evidence.
use super::*;
use codetether_question::Action;

#[tokio::test]
async fn custom_answer_is_paired_with_its_question_and_consumed_once() {
    let id = "question-human-reply";
    let question = "May I run the scoped Terraform plan?";
    let answer = "Instead of asking if you can run it, explain why and what changes you expect.";
    let job = tokio::spawn(runtime::scope(id.into(), async move {
        let result = QuestionTool::new()
            .execute(json!({
                "question": question, "options": ["Approve"], "__ct_session_id": id
            }))
            .await
            .unwrap();
        let replies = runtime::take_replies(id);
        assert!(runtime::take_replies(id).is_empty());
        (result, replies)
    }));
    tokio::time::timeout(std::time::Duration::from_secs(2), async {
        while runtime::pending(id).is_none() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert!(runtime::take_replies("another-session").is_empty());
    assert!(runtime::act(id, Action::Text(answer.into())));
    assert!(runtime::act(id, Action::Submit));
    let (result, replies) = job.await.unwrap();
    assert!(result.success);
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0].questions, question);
    assert_eq!(replies[0].answers, answer);
    assert!(runtime::take_replies(id).is_empty());
}
