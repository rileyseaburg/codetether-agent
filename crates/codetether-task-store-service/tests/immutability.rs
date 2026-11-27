mod support;
use codetether_task_store_service::Store;
use support::{add, call, status};

#[test]
fn saved_requirements_and_history_survive_completion_and_restart() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::new(directory.path().into());
    call(&store, Some(add()), false).unwrap();
    let mut rewritten = add();
    rewritten["content"] = "easier requirement".into();
    assert!(call(&store, Some(rewritten), false).is_err());
    call(&store, Some(status("in_progress")), false).unwrap();
    assert!(call(&store, Some(status("done")), false).is_err());
    assert_eq!(call(&store, None, false).unwrap().events.len(), 2);
    call(&store, Some(status("done")), true).unwrap();
    let restarted = Store::new(directory.path().into());
    let events = call(&restarted, None, false).unwrap().events;
    assert_eq!(events.len(), 3);
    assert_eq!(events[0], add());
    assert!(
        events[2]["note"]
            .as_str()
            .unwrap()
            .contains("Service verification")
    );
}

#[test]
fn unknown_task_and_missing_evidence_cannot_be_completed() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::new(directory.path().into());
    assert!(call(&store, Some(status("done")), true).is_err());
    call(&store, Some(add()), false).unwrap();
    let mut done = status("done");
    done["note"] = "".into();
    assert!(call(&store, Some(done), true).is_err());
    assert_eq!(call(&store, None, false).unwrap().events.len(), 1);
}
