use crate::loop_support::State;

#[tokio::test]
async fn bookkeeping_stop_cannot_restart_as_a_goal_provider_retry() {
    let mut host = State::new();
    let error = anyhow::Error::new(codetether_prompt_loop::tool_driver::StateReadLoop(
        "REPEATED_STATE_READ: service unavailable".into(),
    ))
    .context("provider request failed");
    assert!(!codetether_prompt_loop::goal_recovery::after(&mut host, &error).await);
    assert_eq!(host.continued, 0);
    assert_eq!(host.progress.goal_failure_repeats, 0);
}
#[tokio::test(start_paused = true)]
async fn alternating_failure_categories_exhaust_goal_recovery() {
    let mut host = State::new();
    for error in ["service unavailable", "request timed out"] {
        assert!(
            codetether_prompt_loop::goal_recovery::after(&mut host, &anyhow::anyhow!(error)).await
        );
    }
    assert!(
        !codetether_prompt_loop::goal_recovery::after(
            &mut host,
            &anyhow::anyhow!("service unavailable")
        )
        .await
    );
    assert_eq!(host.continued, 2);
    assert_eq!(host.progress.goal_failure_repeats, 3);
    assert_eq!(host.status, Some(codetether_goal_core::GoalStatus::Paused));
}
