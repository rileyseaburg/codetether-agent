//! Slow receivers never block producers or discard retained terminal state.
use codetether_review_progress::{Id, ProgressHub, ReviewStage, Update};
use tokio::sync::broadcast::error::TryRecvError;

#[test]
fn lag_and_disconnect_preserve_latest() {
    let hub = ProgressHub::new(1, 2).unwrap();
    let id = Id::new("review").unwrap();
    let mut slow = hub.subscribe();
    hub.admit(id.clone(), Id::new("task").unwrap()).unwrap();
    for _ in 0..10_000 {
        hub.heartbeat(&id).unwrap();
    }
    assert!(matches!(slow.try_recv(), Err(TryRecvError::Lagged(_))));
    assert_eq!(hub.latest(&id).unwrap().sequence, 10_001);
    drop(slow);
    let end = hub
        .publish(&id, Update::stage(ReviewStage::Cancelled))
        .unwrap();
    let mut reconnected = hub.subscribe();
    assert_eq!(hub.latest(&id).unwrap(), end);
    assert!(matches!(reconnected.try_recv(), Err(TryRecvError::Empty)));
}

#[test]
fn full_registry_requires_explicit_terminal_release() {
    assert!(ProgressHub::new(0, 1).is_err());
    assert!(ProgressHub::new(1, 0).is_err());
    let hub = ProgressHub::new(1, 2).unwrap();
    let id = Id::new("first").unwrap();
    let task = Id::new("task").unwrap();
    hub.admit(id.clone(), task.clone()).unwrap();
    assert!(hub.release(&id).is_err());
    assert!(hub.admit(id.clone(), task.clone()).is_err());
    hub.publish(&id, Update::stage(ReviewStage::Failed))
        .unwrap();
    assert!(hub.admit(Id::new("second").unwrap(), task.clone()).is_err());
    assert!(hub.latest(&id).unwrap().stage.is_terminal());
    hub.release(&id).unwrap();
    assert!(hub.latest(&id).is_none());
    hub.admit(Id::new("second").unwrap(), task).unwrap();
}
