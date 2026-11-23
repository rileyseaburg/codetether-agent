//! Verify heartbeat fencing survives cloned progress and repeated ticks.
use super::{TaskProgressState, progress};
use crate::worker::prepare_extended_heartbeat;

#[test]
fn snapshots_advance_sequence_without_new_task_checkpoints() {
    let mut state = TaskProgressState::default();
    state.task_id = Some("task".into());
    assert!(progress::payload(state.clone()).is_none());
    state.run_id = Some("run".into());
    let snapshot = state.clone();
    for (state, sequence) in [(state.clone(), 1), (snapshot.clone(), 2)] {
        let progress = progress::payload(state).unwrap();
        let (_, body) = prepare_extended_heartbeat("worker", progress, 600).unwrap();
        assert_eq!(body["run_id"], "run");
        assert_eq!(body["checkpoint_seq"], sequence);
        assert_eq!(body["checkpoint"]["checkpoints_reached"], 0);
        assert_eq!(body["lease_extension_seconds"], 600);
    }
    state.clear();
    assert!(progress::payload(state.clone()).is_none());
    state.task_id = Some("next-task".into());
    state.run_id = Some("next-run".into());
    assert_eq!(progress::payload(state).unwrap()["checkpoint_seq"], 1);
    assert_eq!(progress::payload(snapshot).unwrap()["checkpoint_seq"], 3);
}

#[test]
fn incomplete_fencing_is_rejected() {
    for progress in [
        serde_json::json!({"task_id":"task", "checkpoint_seq":1}),
        serde_json::json!({"task_id":"task", "run_id":"run"}),
        serde_json::json!({"task_id":"task", "run_id":"run", "checkpoint_seq":0}),
        serde_json::json!({"task_id":"task", "run_id":"run", "checkpoint_seq":2147483648_u64}),
    ] {
        assert!(prepare_extended_heartbeat("worker", progress, 600).is_err());
    }
}
