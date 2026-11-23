//! Verify the release wire contract retains the server-issued claim identity.
use codetether_a2a_http::worker::Payload;
use codetether_a2a_worker_core::task_timeline::TaskTimeline;

#[test]
fn release_preserves_claimed_run_and_legacy_absence() {
    let mut timeline = TaskTimeline::new("task", 60);
    for run in [None, Some("first-run"), Some("replacement-run")] {
        timeline.set_run_id(run.map(str::to_owned));
        let payload = Payload {
            task_id: "task",
            run_id: timeline.run_id(),
            status: "completed",
            result: Some("done".into()),
            error: None,
            session_id: None,
            diagnostics: None,
        };
        let body = serde_json::to_value(payload).unwrap();
        assert_eq!(body["task_id"], "task");
        match run {
            Some(run) => assert_eq!(body["run_id"], run),
            None => assert!(body.get("run_id").is_none()),
        }
    }
}
