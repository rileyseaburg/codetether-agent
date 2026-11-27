use codetether_tool_progress::{MetadataSink, current_metadata, with_metadata};
use serde_json::json;
use std::sync::{Arc, Mutex};

#[tokio::test]
async fn nested_absence_masks_parent_and_escaped_handles_expire() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let output = Arc::clone(&seen);
    let sink = MetadataSink::new(move |value| output.lock().unwrap().push(value));
    let escaped = with_metadata(Some(sink), async {
        let parent = current_metadata().unwrap();
        parent.send(json!("parent"));
        with_metadata(None, async {
            assert!(current_metadata().is_none());
        })
        .await;
        assert!(current_metadata().is_some());
        parent
    })
    .await;
    escaped.send(json!("late"));
    assert!(current_metadata().is_none());
    assert_eq!(*seen.lock().unwrap(), vec![json!("parent")]);
}

#[tokio::test]
async fn parallel_scopes_do_not_cross_route() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let a = Arc::clone(&seen);
    let b = Arc::clone(&seen);
    let left = with_metadata(
        Some(MetadataSink::new(move |v| {
            a.lock().unwrap().push(("left", v));
        })),
        async {
            tokio::task::yield_now().await;
            current_metadata().unwrap().send(json!(1));
        },
    );
    let right = with_metadata(
        Some(MetadataSink::new(move |v| {
            b.lock().unwrap().push(("right", v));
        })),
        async {
            current_metadata().unwrap().send(json!(2));
        },
    );
    tokio::join!(left, right);
    let values = seen.lock().unwrap();
    assert_eq!(values.len(), 2);
    assert!(values.contains(&("left", json!(1))));
    assert!(values.contains(&("right", json!(2))));
}
