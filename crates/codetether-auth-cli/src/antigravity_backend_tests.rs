//! Mocked-local Vault integration, using the production import and storage path.
use super::{Backend, Host};
use crate::antigravity::vault_fixture as fixture;
use crate::antigravity::{
    flow,
    test_host::{MemoryHost, args},
};
use codetether_secrets::{ProviderSecrets, SecretsManager};

#[tokio::test]
async fn antigravity_vault_import_roundtrips_pair_and_configuration() {
    let (manager, server) = fixture::start(MemoryHost::configured().record).await;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("jetski-standalone-oauth-token");
    std::fs::write(
        &path,
        r#"{"token":{"access_token":"fixture-access","refresh_token":"fixture-grant"}}"#,
    )
    .unwrap();
    let mut backend = Backend(&manager);
    assert!(
        flow::run(args(false), Some(&path), |_| None, &mut backend)
            .await
            .unwrap()
    );
    let stored = backend.load().await.unwrap();
    assert_eq!(stored.extra["client_id"], "vault-client");
    assert_eq!(stored.extra["client_secret"], "vault-secret");
    assert_eq!(stored.extra["refresh_token"], "fixture-grant");
    assert_eq!(stored.extra["project_id"], "existing-project");
    assert_eq!(stored.extra["unrelated"], 42);
    assert!(stored.extra.contains_key("antigravity_oauth"));
    server.abort();
}

#[tokio::test]
async fn antigravity_backend_propagates_unconfigured_vault_errors() {
    let manager = SecretsManager::default();
    let mut backend = Backend(&manager);
    assert!(backend.load().await.is_err());
    assert!(backend.save(ProviderSecrets::default()).await.is_err());
}
