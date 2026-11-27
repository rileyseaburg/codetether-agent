mod support;
use codetether_task_store_service::Store;
use support::{add, call};

#[test]
fn import_preserves_history_and_never_overwrites_an_existing_journal() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::new(directory.path().into());
    let text = format!("{}\n", add());
    let key = "/workspace/session.tasks.jsonl";
    assert!(store.import(1000, key, text.trim_end()).is_err());
    assert!(store.import(1000, key, &format!("{text}{text}")).is_err());
    store.import(1000, key, &text).unwrap();
    assert!(store.import(1000, key, &text).is_err());
    assert_eq!(call(&store, None, false).unwrap().events, vec![add()]);
}
