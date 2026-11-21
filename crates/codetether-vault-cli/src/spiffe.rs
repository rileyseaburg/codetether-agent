//! Synchronize with SPIRE for Vault login or non-secret status diagnostics.

use super::{
    spiffe_args::{SpiffeLoginArgs, SpiffeStatusArgs},
    spiffe_source::resolve_source,
};
use anyhow::{Context, Result};
use codetether_secrets::spiffe::SpiffeAuth;

pub(super) async fn login(address: &str, args: &SpiffeLoginArgs) -> Result<String> {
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
        source,
        args.trust_domain.as_deref(),
        args.spiffe_id.as_deref(),
    )?;
    let (token, report) = auth.exchange_token().await?;
    eprintln!(
        "Synced SPIRE identity: {} (bundle_synced={})",
        report.spiffe_id, report.bundle_synced
    );
    Ok(token)
}

pub(super) async fn status(args: &SpiffeStatusArgs) -> Result<()> {
    let source = resolve_source(args.socket.as_deref(), args.svid_file.as_ref())?;
    let report = codetether_secrets::spiffe::inspect(
        &source,
        &args.audience,
        args.trust_domain.as_deref(),
        args.spiffe_id.as_deref(),
    )
    .await?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
