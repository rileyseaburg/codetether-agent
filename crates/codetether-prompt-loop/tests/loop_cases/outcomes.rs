use crate::loop_support::State;
#[tokio::test]
async fn lifecycle_reports_exhaustion_only_for_the_bounded_run() {
    let mut exhausted = State::new();
    exhausted.terminal = false;
    let mut completed = State::new();
    let (exhausted, completed) = tokio::join!(
        codetether_prompt_loop::lifecycle::run(&mut exhausted),
        codetether_prompt_loop::lifecycle::run(&mut completed)
    );
    assert!(exhausted.unwrap().budget_exhausted);
    assert!(!completed.unwrap().budget_exhausted);
}
