//! Acquire privately, validate least privilege, then atomically replace login state.

use super::args::Login;
use anyhow::Result;
use codetether_secrets::login;
#[path = "login_acquire.rs"]
mod acquire;

pub(super) async fn run(method: Login) -> Result<()> {
    run_profile(method, login::current()?).await
}

pub(crate) async fn run_profile(method: Login, mut profile: login::Profile) -> Result<()> {
    eprintln!("Vault server: {}", profile.address);
    let mut identity = crate::identity_login::declaration(&method);
    if let Some(auth) = &identity {
        auth.validate(&profile.address)?;
    }
    let (candidate, spiffe) = acquire::run(&profile.address, method).await?;
    let facts = login::validate::token(&profile.address, &candidate).await?;
    profile.token = if spiffe.is_none() {
        Some(candidate)
    } else {
        None
    };
    profile.spiffe = spiffe;
    if let Some(settings) = &profile.spiffe {
        identity = Some(login::IdentityAuth::Spiffe {
            settings: settings.clone(),
        });
    }
    profile.identity = identity;
    login::save(&profile)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "authenticated": true,
            "address": profile.address,
            "facts": facts,
            "saved": true,
            "credential_source": if profile.spiffe.is_some() { "saved_spiffe" } else { "saved_token" },
            "scope": "CodeTether user profile; existing processes and shell environment are unchanged"
        }))?
    );
    if std::env::var("CODETETHER_VAULT_SOURCE").as_deref() == Ok("env") {
        eprintln!(
            "CODETETHER_VAULT_SOURCE=env bypasses this saved profile; unset it to use the new login."
        );
    }
    Ok(())
}
