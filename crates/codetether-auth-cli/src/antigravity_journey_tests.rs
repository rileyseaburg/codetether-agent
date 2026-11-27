//! Connected mocked-local sign-in/import -> Vault -> new provider -> refresh.
#[path = "antigravity_journey_host.rs"]
mod host;
#[path = "antigravity_journey_http.rs"]
mod http;
#[path = "antigravity_journey_reload.rs"]
mod reload;
#[path = "antigravity_journey_run.rs"]
mod run;
use super::vault_fixture as vault;

fn count(seen: &http::Requests, needle: &str) -> usize {
    seen.lock()
        .unwrap()
        .iter()
        .filter(|request| request.contains(needle))
        .count()
}

#[tokio::test]
async fn antigravity_login_vault_reload_and_provider_refresh() {
    tokio::time::timeout(std::time::Duration::from_secs(10), run::journey(true))
        .await
        .unwrap();
}

#[tokio::test]
async fn antigravity_import_vault_reload_and_provider_refresh() {
    tokio::time::timeout(std::time::Duration::from_secs(10), run::journey(false))
        .await
        .unwrap();
}
