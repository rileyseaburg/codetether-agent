//! Recover both process-wide and per-consumer caches after explicit login repair.
use super::{App, fixture};
use codetether_application_providers::{Application, cache::RegistryCache};
use codetether_secrets::login;
use std::sync::Arc;
pub async fn run() {
    let cache = RegistryCache::<App>::new();
    assert!(cache.get().await.unwrap().list().is_empty());
    assert!(App::cache().get().is_none());
    let (address, server) = fixture::start().await;
    let mut profile = login::Profile::without_token(address);
    for token in ["fixture-expired", "fixture-read-denied"] {
        profile.token = Some(token.into());
        login::save(&profile).unwrap();
        let error = cache.get().await.unwrap_err();
        assert!(error.to_string().contains("Vault provider"), "{error:#}");
        assert!(App::cache().get().is_none());
    }
    profile.token = Some("fixture-good".into());
    login::save(&profile).unwrap();
    let registry = cache.get().await.unwrap();
    assert_eq!(registry.list(), ["openai-codex"]);
    let (provider, _) = registry
        .resolve_model("openai-codex/gpt-6-astra-fast:high")
        .unwrap();
    assert_eq!(provider.name(), "openai-codex");
    assert!(Arc::ptr_eq(&registry, &cache.get().await.unwrap()));
    assert!(Arc::ptr_eq(&registry, App::cache().get().unwrap()));
    server.abort();
}
