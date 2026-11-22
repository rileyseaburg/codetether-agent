//! Inspect SPIRE metadata independently of saved Vault authentication.
use crate::{spiffe_args::SpiffeStatusArgs, spiffe_source::resolve_source};

pub(crate) async fn status(args: &SpiffeStatusArgs) -> anyhow::Result<()> {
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
