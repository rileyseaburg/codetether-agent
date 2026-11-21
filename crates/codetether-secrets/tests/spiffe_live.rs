//! Opt-in real SPIRE/Vault checks. Requires an enrolled Workload API socket
//! and explicit VAULT_AUTH_METHOD=spiffe configuration; never prints credentials.

use codetether_secrets::{SecretsManager, spiffe};

#[tokio::test]
#[ignore = "requires enrolled SPIRE socket and app-scoped Vault role"]
async fn spiffe_live_authentication_and_resync() -> anyhow::Result<()> {
    let auth = spiffe::configured()?.expect("explicit SPIFFE configuration required");
    let manager = SecretsManager::from_spiffe(auth, None, None).await?;
    let report = manager.spiffe_sync_report().expect("SPIFFE report");
    assert!(report.bundle_synced, "live signature verification required");
    assert_eq!(report.source, "spire_workload_api");
    let providers = manager.list_configured_providers().await?;
    assert!(!providers.is_empty(), "provider metadata must be readable");
    let refreshed = manager.sync_spiffe().await?.expect("resync report");
    assert!(refreshed.bundle_synced);
    assert_eq!(refreshed.spiffe_id, report.spiffe_id);
    println!("SPIRE identity: {}", report.spiffe_id);
    println!(
        "Verified bundle; Vault login and resync; provider count: {}",
        providers.len()
    );
    Ok(())
}
