//! A rejected Vault token re-exchanges a rotated SVID using the saved method.
use super::*;

#[tokio::test]
async fn native_spiffe_profile_reauthenticates_after_rejection() {
    let server = Fixture::new(vec![
        (200, response::login()),
        (403, response::error()),
        (200, response::login()),
        (200, response::read(json!({"api_key":"fixture-key"}))),
    ])
    .await;
    let file = tempfile::NamedTempFile::new().unwrap();
    let first = write_svid(file.path(), "first");
    let mut saved = profile(&server.address, file.path());
    saved.token = Some("stale-profile-token-must-not-be-used".into());
    let manager = saved.authenticate(None, None).await.unwrap();
    assert!(manager.spiffe_sync_report().is_some());
    let second = write_svid(file.path(), "rotated");
    let result = manager
        .read_provider_secrets("test")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(result.api_key.as_deref(), Some("fixture-key"));
    let calls = server.calls.lock().unwrap();
    assert_eq!(calls.requests.len(), 4);
    assert_eq!(calls.requests[0].1, "/v1/auth/spiffe/login");
    assert_eq!(calls.requests[0].2["jwt"], first);
    assert_eq!(calls.requests[2].2["jwt"], second);
    assert!(
        !calls
            .tokens
            .iter()
            .any(|token| token.contains("stale-profile"))
    );
}

#[tokio::test]
async fn native_spiffe_unavailable_source_does_not_fall_back_to_token() {
    let server = Fixture::new(vec![]).await;
    let dir = tempfile::tempdir().unwrap();
    let mut saved = profile(&server.address, &dir.path().join("missing"));
    saved.token = Some("stale".into());
    assert!(saved.authenticate(None, None).await.is_err());
    let file = dir.path().join("wrong-id");
    write_svid(&file, "wrong");
    let mut saved = profile(&server.address, &file);
    saved.spiffe.as_mut().unwrap().spiffe_id = "spiffe://example.org/other".into();
    assert!(saved.authenticate(None, None).await.is_err());
    assert!(server.calls.lock().unwrap().requests.is_empty());
}
