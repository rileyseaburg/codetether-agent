//! Concrete missing-path and unreadable-path boundaries for cache selection.
use super::{
    flow::run,
    test_host::{MemoryHost, args},
};

#[tokio::test]
async fn antigravity_nonexistent_cache_path_enters_login() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing-cache");
    let mut host = MemoryHost::configured();
    assert!(
        !run(args(false), Some(&path), |_| None, &mut host)
            .await
            .unwrap()
    );
    assert_eq!((host.logins, host.writes), (1, 1));
}

#[tokio::test]
async fn antigravity_existing_unreadable_cache_path_does_not_enter_login() {
    // A directory cannot be read as a cache file, even when CI runs as root.
    let dir = tempfile::tempdir().unwrap();
    let mut host = MemoryHost::configured();
    let error = run(args(false), Some(dir.path()), |_| None, &mut host)
        .await
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("Could not import Antigravity cache")
    );
    assert_eq!((host.logins, host.writes), (0, 0));
}
