//! Visible work or a new goal breaks the hidden-only streak.
use super::*;

#[test]
fn visible_content_and_tools_restart_the_allowance() {
    let visible = ContentPart::Text {
        text: "done".into(),
    };
    let tool = ContentPart::ToolCall {
        id: "call".into(),
        name: "rg".into(),
        arguments: "{}".into(),
        thought_signature: None,
    };
    for part in [visible, tool] {
        let mut state = LoopState::new(None);
        let mut response = hidden();
        let retry = |state: &mut LoopState, response: &CompletionResponse| {
            state
                .thinking_recovery(response, "zai", "glm-5.4", 0)
                .unwrap()
        };
        let first = retry(&mut state, &response).unwrap();
        response.message.content.push(part);
        assert!(retry(&mut state, &response).is_none());
        assert_eq!(state.thinking_length_retries("zai", "glm-5.4"), 0);
        assert_eq!(retry(&mut state, &hidden()), Some(first));
        state.reset_goal_turn();
        assert_eq!(retry(&mut state, &hidden()), Some(first));
    }
}
