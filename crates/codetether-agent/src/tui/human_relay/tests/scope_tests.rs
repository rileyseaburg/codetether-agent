//! Keep large prompt futures out of nested task-local scope frames.

use crate::tui::human_relay::runtime;

#[tokio::test]
async fn nested_scope_keeps_large_prompt_on_heap() {
    let payload = [7_u8; 65_536];
    let prompt = async move {
        tokio::task::yield_now().await;
        assert!(runtime::available());
        assert!(codetether_question::runtime::available());
        std::hint::black_box(payload)[0]
    };
    let scoped = runtime::scope_with_question("scope-size-test".into(), prompt);
    assert!(std::mem::size_of_val(&scoped) < 1024);
    assert_eq!(scoped.await, 7);
    assert!(!runtime::available());
    assert!(!codetether_question::runtime::available());
}

#[tokio::test]
async fn relay_scope_keeps_large_prompt_on_heap() {
    let payload = [9_u8; 65_536];
    let scoped = runtime::scope("relay-size-test".into(), async move {
        tokio::task::yield_now().await;
        std::hint::black_box(payload)[0]
    });
    assert!(std::mem::size_of_val(&scoped) < 1024);
    assert_eq!(scoped.await, 9);
}
