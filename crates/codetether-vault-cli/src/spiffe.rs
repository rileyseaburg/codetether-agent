//! Synchronize with SPIRE for Vault login or non-secret status diagnostics.

use super::{
    spiffe_args::{SpiffeAction, SpiffeArgs, SpiffeLoginArgs},
    spiffe_source::resolve_source,
};
use anyhow::{Context, Result};
use codetether_secrets::spiffe::SpiffeAuth;
#[path = "spiffe_inspect.rs"]
mod inspect;

/// Execute `codetether vault spiffe` (`status`, `doctor`, or `setup`).
pub(super) async fn execute(args: SpiffeArgs) -> Result<()> {
    match args.action {
        None => inspect::status(&args.status).await,
        Some(SpiffeAction::Status(status_args)) => inspect::status(&status_args).await,
        Some(SpiffeAction::Doctor(doctor_args)) => super::spiffe_doctor::run(&doctor_args).await,
        Some(SpiffeAction::Setup(setup_args)) => super::spiffe_setup::execute(setup_args).await,
    }
}

pub(super) async fn login(
    address: &str,
    args: &SpiffeLoginArgs,
) -> Result<(String, codetether_secrets::login::SavedSpiffe)> {
    let role = args
        .role
        .clone()
        .filter(|val| !val.trim().is_empty())
        .or_else(|| {
            std::env::var("VAULT_ROLE")
                .ok()
                .filter(|val| !val.trim().is_empty())
        })
        .context("Pass --role (or set VAULT_SPIFFE_ROLE / VAULT_ROLE)")?;
    let source = resolve_source(args.socket.as_deref(), args.svid_file.as_ref())?;
    let auth = SpiffeAuth::new(
        address,
        &role,
        &args.mount,
        &args.audience,
        source.clone(),
        args.trust_domain.as_deref(),
        args.spiffe_id.as_deref(),
    )?;
    let (token, report) = auth.exchange_token().await?;
    eprintln!(
        "Synced SPIRE identity: {} (bundle_synced={})",
        report.spiffe_id, report.bundle_synced
    );
    Ok((
        token,
        codetether_secrets::login::SavedSpiffe {
            role,
            mount: args.mount.clone(),
            audience: args.audience.clone(),
            source,
            trust_domain: report.trust_domain,
            spiffe_id: report.spiffe_id,
        },
    ))
}
