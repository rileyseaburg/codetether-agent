use codetether_tool_progress::{MetadataSink, with_metadata};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
#[test]
fn dropping_an_unpolled_scope_invalidates_captured_clones() {
    let count = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&count);
    let sink = MetadataSink::new(move |_| {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    let scope = with_metadata(Some(sink.clone()), std::future::pending::<()>());
    drop(scope);
    sink.send(serde_json::json!({"late": true}));
    assert_eq!(count.load(Ordering::SeqCst), 0);
}
