use crate::loop_support::State;
#[tokio::test]
async fn accounting_failure_stops_before_response_or_provider_recovery() {
    let mut host = State::new();
    host.fail_accounting = true;
    host.progress.goal_failure_repeats = 2;
    let baseline = host.progress.goal_accounted_at;
    let error = codetether_prompt_loop::lifecycle::run(&mut host)
        .await
        .unwrap_err();
    assert!(error.is::<codetether_prompt_loop::usage::AccountingFailed>());
    assert!(format!("{error:#}").contains("journal service unavailable"));
    assert_eq!(
        (host.sent, host.handled, host.recovered, host.continued),
        (1, 0, 0, 0)
    );
    assert_eq!(host.accounted_tokens, 15);
    assert_eq!(host.progress.goal_accounted_at, baseline);
    assert_eq!(host.progress.goal_failure_repeats, 2);
}
#[tokio::test]
async fn successful_accounting_advances_baseline_and_resets_failures() {
    let mut host = State::new();
    host.progress.goal_failure_repeats = 2;
    host.progress.goal_failure_signature = Some("timeout".into());
    host.progress.goal_accounted_at -= std::time::Duration::from_secs(1);
    let baseline = host.progress.goal_accounted_at;
    codetether_prompt_loop::lifecycle::run(&mut host)
        .await
        .unwrap();
    assert!(host.progress.goal_accounted_at > baseline);
    assert_eq!(host.progress.goal_failure_repeats, 0);
    assert!(host.progress.goal_failure_signature.is_none());
    assert_eq!(host.accounted_tokens, 15);
    assert_eq!(host.handled, 1);
}
