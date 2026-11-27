//! Mocked-local journeys through the same flow used by the CLI.
use super::run;
use crate::antigravity::test_host::{MemoryHost, args};
use serde_json::json;

#[tokio::test]
async fn antigravity_login_or_missing_cache_preserves_refresh_identity_and_metadata() {
    for login in [false, true] {
        let mut host = MemoryHost::configured();
        let imported = run(args(login), None, |_| None, &mut host).await.unwrap();
        assert!(!imported);
        assert_eq!((host.logins, host.writes), (1, 1));
        assert_eq!(host.record.extra["client_secret"], "vault-secret");
        assert_eq!(host.record.extra["oauth_provider"], "antigravity");
        assert_eq!(host.record.extra["project_id"], "existing-project");
        assert_eq!(host.record.extra["unrelated"], 42);
        assert!(host.record.extra.contains_key("antigravity_oauth"));
    }
}

#[tokio::test]
async fn antigravity_imports_cache_without_browser_or_environment_and_honors_project() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("jetski-standalone-oauth-token");
    let cache = json!({"token": {"access_token": "cached-access",
        "refresh_token": "cached-refresh", "expires_in": 3600}});
    std::fs::write(&path, cache.to_string()).unwrap();
    let mut host = MemoryHost::configured();
    let mut options = args(false);
    options.project = Some("override-project".into());
    let imported = run(options, Some(&path), |_| None, &mut host)
        .await
        .unwrap();
    assert!(imported);
    assert_eq!((host.logins, host.writes), (0, 1));
    assert_eq!(host.record.extra["access_token"], "cached-access");
    assert_eq!(host.record.extra["refresh_token"], "cached-refresh");
    assert_eq!(host.record.extra["client_secret"], "vault-secret");
    assert_eq!(host.record.extra["project_id"], "override-project");
    assert_eq!(host.record.extra["expiry_date"], 0);
}
