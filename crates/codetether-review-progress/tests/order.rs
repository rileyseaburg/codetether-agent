//! Producers serialize publication; terminals cannot be overwritten.
use codetether_review_progress::{Id, ProgressHub, ReviewStage, Update};

#[test]
fn sequence_and_terminal_are_stable() {
    let hub = ProgressHub::new(4, 8).unwrap();
    let review = Id::new("review-1").unwrap();
    let task = Id::new("task-1").unwrap();
    let mut subscriber = hub.subscribe();
    assert_eq!(hub.admit(review.clone(), task.clone()).unwrap().sequence, 1);
    let queued = hub
        .publish(&review, Update::stage(ReviewStage::Queued))
        .unwrap();
    assert_eq!(queued.sequence, 2);
    assert_eq!(subscriber.try_recv().unwrap().task_id, task);
    assert_eq!(subscriber.try_recv().unwrap(), queued);
    let end = hub
        .publish(&review, Update::stage(ReviewStage::Passed))
        .unwrap();
    assert!(
        hub.publish(&review, Update::stage(ReviewStage::Failed))
            .is_err()
    );
    assert_eq!(hub.latest(&review).unwrap(), end);
    assert!(hub.heartbeat(&review).is_err());
    assert_eq!(hub.latest(&review).unwrap(), end);
}

#[test]
fn concurrent_producers_deliver_monotonic_sequences() {
    let hub = ProgressHub::new(1, 128).unwrap();
    let id = Id::new("concurrent").unwrap();
    hub.admit(id.clone(), Id::new("task").unwrap()).unwrap();
    let mut receiver = hub.subscribe();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            let hub = &hub;
            let id = &id;
            scope.spawn(move || {
                for _ in 0..16 {
                    hub.heartbeat(id).unwrap();
                }
            });
        }
    });
    for sequence in 2..=65 {
        assert_eq!(receiver.try_recv().unwrap().sequence, sequence);
    }
    assert_eq!(hub.latest(&id).unwrap().sequence, 65);
}
