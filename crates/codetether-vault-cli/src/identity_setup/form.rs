//! Ask for explicit endpoint/role choices; never derive trust from DNS or hostnames.
use super::{defaults::Defaults, prompt::Prompt};
use anyhow::Result;
use codetether_secrets::login::{IdentityAuth, IdentityConfig};
use std::io::{BufRead, Write};

pub(super) async fn collect<R: BufRead, W: Write>(
    ui: &mut Prompt<R, W>,
    defaults: &Defaults,
) -> Result<IdentityConfig> {
    let get = |key: &str| defaults.get(key).map(String::as_str).unwrap_or("");
    let address = codetether_secrets::login::normalize(&ui.ask("Vault URL", get("address"))?)?;
    let method = loop {
        let method = ui.ask(
            "Method (spiffe / device / oidc)",
            defaults
                .get("method")
                .map(String::as_str)
                .unwrap_or("device"),
        )?;
        if matches!(method.as_str(), "spiffe" | "device" | "oidc") {
            break method;
        }
        ui.say("Choose spiffe, device, or oidc.")?;
    };
    // Switching method must not carry a mount or role from the old method.
    let same = get("method").is_empty() || get("method") == method;
    let mount_default = if same && !get("mount").is_empty() {
        get("mount")
    } else if method == "device" {
        "jwt"
    } else {
        &method
    };
    let mount = ui.ask("Vault authentication mount", mount_default)?;
    let role = ui.ask(
        "Vault role supplied by your administrator",
        if same { get("role") } else { "" },
    )?;
    let auth = match method.as_str() {
        "spiffe" => super::spiffe::collect(ui, defaults, mount, role).await?,
        "device" => IdentityAuth::Device {
            issuer: ui.ask(
                "Exact OIDC issuer URL (including realm, if any)",
                get("issuer"),
            )?,
            client_id: ui.ask("Public device client ID (not a secret)", get("client_id"))?,
            mount,
            role,
        },
        _ => IdentityAuth::Oidc { mount, role },
    };
    let config = IdentityConfig { address, auth };
    config.validate()?;
    Ok(config)
}
