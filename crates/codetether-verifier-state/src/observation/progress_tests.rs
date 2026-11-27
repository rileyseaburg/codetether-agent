//! Unexecuted regressions for metadata-only verifier progress.
use super::{ObservationStore, ReviewStage, RunState, ToolKind};
use std::sync::Arc;

#[test]
fn routing_updates_preserve_progress_and_tool_counts() {
    let store = Arc::new(ObservationStore::default());
    let mut ticket = store.start();
    let progress = ticket.progress();
    progress.tool_started(ToolKind::Read);
    let before = store.latest().unwrap().progress;
    progress.heartbeat();
    ticket.requested("provider/alias".into());
    ticket.resolved("provider", "actual");
    let current = store.latest().unwrap();
    assert!(current.progress.sequence > before.sequence);
    assert_eq!(current.progress.stage, ReviewStage::ToolStarted);
    assert_eq!(current.progress.counts.tools_started, 1);
    assert_eq!(current.resolved_model.as_deref(), Some("actual"));
    progress.tool_finished(ToolKind::Read);
    ticket.finish(&Ok("VERDICT: PASS".into()));
    let finished = store.latest().unwrap();
    assert!(matches!(finished.state, RunState::Pass));
    assert_eq!(finished.progress.stage, ReviewStage::Passed);
    assert_eq!(finished.progress.counts.tools_finished, 1);
}

#[test]
fn older_progress_and_completion_cannot_replace_newer_attempt() {
    let store = Arc::new(ObservationStore::default());
    let first = store.start();
    let progress = first.progress();
    let second = store.start();
    let sequence = store.latest().unwrap().progress.sequence;
    progress.tool_started(ToolKind::Other);
    drop(first);
    let latest = store.latest().unwrap();
    assert_eq!(latest.verification_id, second.id());
    assert_eq!(latest.progress.sequence, sequence);
}

#[test]
fn dropping_ticket_stops_future_progress_updates() {
    let store = Arc::new(ObservationStore::default());
    let ticket = store.start();
    let progress = ticket.progress();
    drop(ticket);
    let terminal = store.latest().unwrap().progress;
    assert_eq!(terminal.stage, ReviewStage::Unavailable);
    progress.heartbeat();
    progress.tool_started(ToolKind::Read);
    assert_eq!(store.latest().unwrap().progress, terminal);
}
