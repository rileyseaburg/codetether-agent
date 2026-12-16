use super::*;
use codetether_provider_core::{ContentPart, FinishReason, Message, Role, Usage};

fn hidden() -> CompletionResponse {
    CompletionResponse {
        message: Message {
            role: Role::Assistant,
            content: vec![ContentPart::Thinking {
                text: "private".into(),
                signature: None,
            }],
        },
        finish_reason: FinishReason::Length,
        usage: Usage {
            completion_tokens: 2000,
            ..Usage::default()
        },
    }
}

#[test]
fn unlimited_step_budget_still_stops_after_two_retries() {
    let mut state = LoopState::new(None);
    state.max_tokens = Some(2000);
    state.tools_executed = 2;
    let mut retry = || state.thinking_recovery(&hidden(), "zai", "glm-5.4", 1);
    assert!(retry().unwrap().unwrap().contains("output limit"));
    assert!(retry().unwrap().unwrap().contains("last retry"));
    let error = anyhow::Error::new(retry().unwrap_err());
    let failure = error.downcast_ref::<ThinkingOnlyExhausted>().unwrap();
    assert_eq!(failure.turns, 3);
    assert_eq!(failure.max_tokens, Some(2000));
    assert_eq!(failure.completion_tokens, 2000);
    assert_eq!((failure.tools_executed, failure.files_touched), (2, 1));
    assert!(!error.to_string().contains("private"));
}

#[path = "thinking_reset_tests.rs"]
mod reset;

#[path = "thinking_length_tests.rs"]
mod lengths;
