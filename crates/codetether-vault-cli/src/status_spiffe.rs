//! Verify saved SPIFFE access without exposing or storing the exchanged token.
use anyhow::{Context, Result};
use codetether_secrets::login;

pub(super) async fn status(profile: &login::Profile) -> Result<()> {
    let saved = profile
        .spiffe
        .as_ref()
        .context("Missing saved SPIFFE settings")?;
    let (token, report) = saved.auth(&profile.address)?.exchange_token().await?;
    let facts = login::validate::token(&profile.address, &token).await?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "address": profile.address,
            "credential_source": "saved_spiffe",
            "credential_present": true,
            "authenticated": true,
            "saved_profile_selected": true,
            "environment_override": false,
            "role": saved.role,
            "auth_mount": saved.mount,
            "spiffe_id": report.spiffe_id,
            "trust_domain": report.trust_domain,
            "bundle_synced": report.bundle_synced,
            "source": report.source,
            "facts": facts,
        }))?
    );
    Ok(())
}
