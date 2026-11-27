//! All terminal stages have the same retention and immutability guarantees.
use codetether_review_progress::{Id, ProgressHub, ReviewStage as S, Update};

#[test]
fn every_terminal_is_retained_and_labels_roundtrip() {
    for terminal in [S::Passed, S::Failed, S::Unavailable, S::Cancelled, S::Stale] {
        let hub = ProgressHub::new(1, 2).unwrap();
        let id = Id::new("review").unwrap();
        hub.admit(id.clone(), Id::new("task").unwrap()).unwrap();
        let event = hub.publish(&id, Update::stage(terminal)).unwrap();
        assert!(terminal.is_terminal());
        assert!(hub.publish(&id, Update::stage(S::ReviewStarted)).is_err());
        assert_eq!(hub.latest(&id).unwrap(), event);
        assert_eq!(serde_json::to_value(terminal).unwrap(), terminal.label());
    }
}

#[test]
fn excessive_capacity_is_rejected_before_allocation() {
    assert!(ProgressHub::new(4097, 1).is_err());
    assert!(ProgressHub::new(1, 65537).is_err());
    assert!(ProgressHub::new(usize::MAX, usize::MAX).is_err());
}
