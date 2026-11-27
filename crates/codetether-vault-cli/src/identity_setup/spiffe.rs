//! Optional inspection of the exact user-confirmed local source, with existing pins.
use super::{defaults::Defaults, prompt::Prompt};
use anyhow::{Result, ensure};
use codetether_secrets::{
    login::{IdentityAuth, SavedSpiffe},
    spiffe::{self, SpiffeSource},
};
use std::io::{BufRead, Write};

pub(super) async fn collect<R: BufRead, W: Write>(
    ui: &mut Prompt<R, W>,
    defaults: &Defaults,
    mount: String,
    role: String,
) -> Result<IdentityAuth> {
    let get = |key: &str| defaults.get(key).map(String::as_str).unwrap_or("");
    let audience = ui.ask(
        "JWT audience",
        if get("audience").is_empty() {
            "vault"
        } else {
            get("audience")
        },
    )?;
    let kind = ui.ask(
        "Source kind (socket / svid_file)",
        if get("kind").is_empty() {
            "socket"
        } else {
            get("kind")
        },
    )?;
    let path = ui.ask(
        "Absolute local source path (socket also accepts unix://)",
        get("path"),
    )?;
    let source = match kind.as_str() {
        "socket" => SpiffeSource::socket(&path)?,
        "svid_file" => SpiffeSource::svid_file(path.into())?,
        _ => anyhow::bail!("Choose socket or svid_file"),
    };
    let mut domain = get("trust_domain").to_owned();
    let mut id = get("spiffe_id").to_owned();
    let mut inspected = false;
    if ui.confirm("Inspect this local source to discover its enrolled identity? (Does not configure Vault trust)")? {
        let pin = |s: &str| if s.is_empty() { None } else { Some(s.to_owned()) };
        let domain_pin = pin(&domain);
        let id_pin = pin(&id);
        let report = tokio::time::timeout(
            std::time::Duration::from_secs(15),
            spiffe::inspect(&source, &audience, domain_pin.as_deref(), id_pin.as_deref()),
        )
        .await?
        .map_err(|err| {
            if crate::spiffe_diag::is_spire_socket_error(&err) {
                err.context("Local SPIRE agent is not reachable. Run 'codetether vault spiffe setup' to start/recover it, then retry 'codetether vault identity setup'.")
            } else {
                err
            }
        })?;
        ensure!(!matches!(source, SpiffeSource::Socket(_)) || report.bundle_synced,
            "SPIRE bundle synchronization required");
        ui.say(&format!("Observed identity: {} (bundle_synced={}). This does not prove Vault access.", report.spiffe_id, report.bundle_synced))?;
        domain = report.trust_domain;
        id = report.spiffe_id;
        inspected = true;
    }
    let (trust_domain, spiffe_id) = super::pins::collect(ui, &domain, &id, inspected)?;
    Ok(IdentityAuth::Spiffe {
        settings: SavedSpiffe {
            role,
            mount,
            audience,
            source,
            trust_domain,
            spiffe_id,
        },
    })
}
