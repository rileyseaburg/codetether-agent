//! Recovery applies to consecutive length stops on the same target.
use super::*;
#[test]
fn only_consecutive_length_stops_for_the_same_target_increase_the_budget() {
    let mut state = LoopState::new(None);
    let mut response = hidden();
    for count in 1..=2 {
        state
            .thinking_recovery(&response, "zai", "glm-5.4", 0)
            .unwrap();
        assert_eq!(state.thinking_length_retries("zai", "glm-5.4"), count);
        assert_eq!(state.thinking_length_retries("other", "glm-5.4"), 0);
        assert_eq!(state.thinking_length_retries("zai", "glm-5.3"), 0);
    }
    state.reset_goal_turn();
    assert_eq!(state.thinking_length_retries("zai", "glm-5.4"), 0);
    state
        .thinking_recovery(&response, "zai", "glm-5.4", 0)
        .unwrap();
    response.finish_reason = FinishReason::Stop;
    state
        .thinking_recovery(&response, "zai", "glm-5.4", 0)
        .unwrap();
    assert_eq!(state.thinking_length_retries("zai", "glm-5.4"), 0);
}
