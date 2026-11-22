//! Non-secret effective login status; workload initialization remains separate.
use anyhow::Result;
use codetether_secrets::login;
#[path = "status_spiffe.rs"]
mod saved_spiffe;

#[path = "status_source.rs"]
mod source;
pub(crate) use source::workload_source;

pub(super) async fn status() -> Result<()> {
    let env_only = std::env::var("CODETETHER_VAULT_SOURCE").as_deref() == Ok("env");
    let method = std::env::var("VAULT_AUTH_METHOD").ok();
    let role = std::env::var("VAULT_ROLE").ok();
    if let Some(source) = workload_source(method.as_deref(), role.as_deref()) {
        println!(
            "{}",
            serde_json::json!({
                "credential_source": source,
                "authenticated": null,
                "note": "Workload authentication is initialized by the runtime, not this status command"
            })
        );
        return Ok(());
    }
    let profile = if env_only {
        login::environment()?
    } else {
        login::current()?
    };
    if profile.spiffe.is_some() {
        return saved_spiffe::status(&profile).await;
    }
    let facts = match &profile.token {
        Some(token) => Some(login::validate::token(&profile.address, token).await?),
        None => None,
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "address": profile.address,
            "credential_present": profile.token.is_some(),
            "authenticated": facts.is_some(),
            "facts": facts,
            "saved_profile_selected": !env_only && login::load()?.is_some(),
            "environment_override": std::env::var("CODETETHER_VAULT_SOURCE").as_deref() == Ok("env")
        }))?
    );
    Ok(())
}
