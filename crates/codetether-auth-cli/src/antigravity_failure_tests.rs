//! Failure paths must not start consent or claim a saved account.
use super::{
    flow::run,
    test_host::{MemoryHost, args},
};

#[tokio::test]
async fn antigravity_malformed_cache_reports_import_error_but_login_bypasses_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("jetski-standalone-oauth-token");
    std::fs::write(&path, "invalid JSON").unwrap();
    let mut host = MemoryHost::configured();
    let error = run(args(false), Some(&path), |_| None, &mut host)
        .await
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("Could not import Antigravity cache")
    );
    assert_eq!((host.logins, host.writes), (0, 0));
    let imported = run(args(true), Some(&path), |_| None, &mut host)
        .await
        .unwrap();
    assert!(!imported);
    assert_eq!((host.logins, host.writes), (1, 1));
}

#[tokio::test]
async fn antigravity_storage_failures_are_not_missing_configuration_or_success() {
    let mut denied = MemoryHost::configured();
    denied.fail_read = true;
    let no_env = |_: &str| panic!("no environment reads after Vault failure");
    let error = run(args(true), None, no_env, &mut denied)
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), "Vault read denied");
    assert_eq!((denied.logins, denied.writes), (0, 0));
    denied.fail_read = false;
    denied.fail_write = true;
    let error = run(args(true), None, |_| None, &mut denied)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("write denied"));
    assert_eq!((denied.logins, denied.writes), (1, 0));
}
