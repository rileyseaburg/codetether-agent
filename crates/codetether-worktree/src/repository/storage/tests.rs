//! Real-filesystem admission regressions; no worker or network is started.
use super::run::{Limits, run};
use std::{cell::Cell, fs};

fn limits() -> Limits {
    Limits { max_checkouts: 1, max_bytes: 1024, min_free_bytes: 1 }
}

#[tokio::test]
async fn retained_count_refuses_work_without_deleting_anything() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("retained")).unwrap();
    fs::write(root.path().join("retained/work"), "unpublished").unwrap();
    let called = Cell::new(false);
    let result = run(root.path(), &root.path().join("new"), limits(), async {
        called.set(true); Ok(())
    }).await;
    assert!(result.is_err(), "exhausted checkout count admitted preparation");
    assert!(!called.get());
    assert_eq!(fs::read_to_string(root.path().join("retained/work")).unwrap(), "unpublished");
}

#[tokio::test]
async fn bytes_and_free_reserve_refuse_preparation() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("retained"), [0; 2048]).unwrap();
    assert!(run(root.path(), &root.path().join("new"), limits(), async { Ok(()) }).await.is_err());
    let reserved = Limits { max_bytes: u64::MAX, min_free_bytes: u64::MAX, ..limits() };
    assert!(run(root.path(), &root.path().join("new"), reserved, async { Ok(()) }).await.is_err());
}

#[tokio::test]
async fn existing_checkout_and_new_checkout_work_with_capacity() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("checkout");
    let generous = Limits { max_bytes: 1 << 20, ..limits() };
    run(root.path(), &target, generous, async { fs::create_dir(&target)?; Ok(()) }).await.unwrap();
    run(root.path(), &target, generous, async { Ok(()) }).await.unwrap();
}

#[tokio::test]
async fn unreadable_root_is_not_unlimited_capacity() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("missing");