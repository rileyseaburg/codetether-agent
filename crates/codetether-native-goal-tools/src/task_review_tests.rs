use super::*;
struct Reviewer;
impl VerifierFactory for Reviewer {
    fn create(_: Option<String>, _: std::path::PathBuf) -> Self {
        Self
    }
}
#[async_trait::async_trait]
impl codetether_goal_verification::VerifierAgent for Reviewer {
    async fn review(&self, request: &VerificationRequest) -> anyhow::Result<String> {
        assert_eq!(request.objective, "Test approval delivery");
        assert_eq!(request.success_criteria[0], request.objective);
        Ok(if request.evidence == "delivery verified" {
            "Evidence inspected\nVERDICT: PASS"
        } else {
            "Delivery untested\nVERDICT: FAIL"
        }
        .into())
    }
}
#[tokio::test]
async fn native_task_review_uses_saved_requirement_and_propagates_verdict() {
    let task = Task {
        id: "t".into(),
        content: "Test approval delivery".into(),
        parent_id: None,
        status: codetether_goal_core::SessionTaskStatus::InProgress,
        last_note: None,
    };
    assert!(
        !verify::<Reviewer>(&task, "code inspected", None, None)
            .await
            .unwrap()
            .success
    );
    assert!(
        verify::<Reviewer>(&task, "delivery verified", None, None)
            .await
            .unwrap()
            .success
    );
}
