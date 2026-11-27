mod support;
use support::Session;
#[tokio::test]
async fn interleaved_plain_and_event_runs_keep_their_own_outcomes() {
    let mut exhausted = Session::new("isolated-exhausted");
    let mut completed = Session::new("isolated-completed");
    completed.exhausted = false;
    let (tx, _rx) = tokio::sync::mpsc::channel(8);
    let workspace = std::path::Path::new(".");
    let (limit, done) = tokio::join!(
        codetether_run_resume::execute_prompt_with_resume(
            &mut exhausted,
            "repair",
            Some(1),
            Some(1),
            workspace
        ),
        codetether_run_resume::execute_prompt_with_resume_events(
            &mut completed,
            "answer",
            Some(1),
            Some(1),
            workspace,
            tx
        )
    );
    assert!(limit.unwrap().budget_exhausted);
    assert!(!done.unwrap().budget_exhausted);
    assert_eq!(exhausted.attempts.len(), 2);
    assert_eq!(completed.attempts.len(), 1);
    assert!(exhausted.checkpoint.is_some());
    assert!(!exhausted.cleared);
    assert!(completed.cleared);
}
