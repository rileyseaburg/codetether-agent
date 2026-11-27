mod bookkeeping_support;
use codetether_prompt_loop::{Call, tool_driver};

#[tokio::test]
async fn alternating_bookkeeping_loop_stops_before_another_tool_or_model_step() {
    let mut host = bookkeeping_support::State::new();
    let mut stopped = false;
    for step in 0..22 {
        let goal = step % 2 == 0;
        let call = Call {
            id: step.to_string(),
            name: if goal { "get_goal" } else { "session_task" }.into(),
            input: if goal {
                serde_json::json!({})
            } else {
                serde_json::json!({"action":"list"})
            },
        };
        match tool_driver::run(&mut host, step, call).await {
            Ok(_) => {}
            Err(error) => {
                assert!(error.to_string().contains("REPEATED_STATE_READ"));
                assert!(error.is::<tool_driver::StateReadLoop>());
                assert!(!codetether_provider_policy::is_retryable_upstream_error(
                    &error
                ));
                stopped = true;
                break;
            }
        }
    }
    assert!(
        stopped,
        "warning-only refusals must not keep the model loop alive"
    );
    assert_eq!(host.executed, 7);
    assert_eq!(host.rejected, 1);
    assert!(
        host.ledger
            .blocked_edit("session_task", &serde_json::json!({"action":"list"}))
            .is_some()
    );
}
