//! Persist settings, then initialize two independent managers from disk alone.
use super::*;

pub(super) async fn run() {
    let server = Fixture::new(vec![(200, response::login()), (200, response::login())]).await;
    let file = tempfile::NamedTempFile::new().unwrap();
    let first = write_svid(file.path(), "first-process");
    crate::login::save(&profile(&server.address, file.path())).unwrap();
    let first_manager = SecretsManager::from_env().await.unwrap();
    assert_eq!(
        first_manager.spiffe_id().as_deref(),
        Some("spiffe://example.org/agent")
    );
    drop(first_manager);
    let second = write_svid(file.path(), "second-process");
    let second_manager = SecretsManager::from_env().await.unwrap();
    assert!(second_manager.spiffe_sync_report().is_some());
    let calls = server.calls.lock().unwrap();
    assert_eq!(calls.requests.len(), 2);
    assert_eq!(calls.requests[0].2["jwt"], first);
    assert_eq!(calls.requests[1].2["jwt"], second);
    drop(calls);
    let loaded = crate::login::load().unwrap().unwrap();
    assert!(loaded.token.is_none());
    assert_eq!(loaded.spiffe.unwrap().role, "agent");
}
