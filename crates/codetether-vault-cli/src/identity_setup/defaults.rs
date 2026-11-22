//! Public suggestions only; environment overrides saved suggestions, never trust.
use anyhow::Result;
use codetether_secrets::{login, spiffe};
use std::collections::BTreeMap;
pub(super) type Defaults = BTreeMap<String, String>;

pub(super) fn load() -> Result<Defaults> {
    let mut values = Defaults::new();
    if let Some(profile) = login::load()? {
        values.insert("address".into(), profile.address);
        if let Some(auth) = profile.identity.or_else(|| {
            profile
                .spiffe
                .map(|settings| login::IdentityAuth::Spiffe { settings })
        }) {
            flatten(&serde_json::to_value(auth)?, &mut values);
        }
    }
    for (key, variable) in [
        ("address", "VAULT_ADDR"),
        ("role", "VAULT_SPIFFE_ROLE"),
        ("mount", "VAULT_AUTH_MOUNT"),
        ("audience", "VAULT_SPIFFE_AUDIENCE"),
        ("trust_domain", "VAULT_SPIFFE_TRUST_DOMAIN"),
        ("spiffe_id", "VAULT_SPIFFE_ID"),
        ("issuer", "CODETETHER_VAULT_DEVICE_ISSUER"),
        ("client_id", "CODETETHER_VAULT_DEVICE_CLIENT_ID"),
    ] {
        if let Ok(value) = std::env::var(variable)
            && !value.trim().is_empty()
        {
            values.insert(key.into(), value);
        }
    }
    let socket = std::env::var("VAULT_SPIFFE_SOCKET")
        .ok()
        .or_else(|| std::env::var("SPIFFE_ENDPOINT_SOCKET").ok());
    if let Some(socket) = socket.filter(|s| !s.trim().is_empty()) {
        values.insert("kind".into(), "socket".into());
        values.insert("path".into(), socket);
    } else if !values.contains_key("path")
        && let Some(path) = spiffe::default_socket_path()
    {
        values.insert("kind".into(), "socket".into());
        values.insert("path".into(), path.to_string_lossy().into_owned());
    }
    if !values.contains_key("method") && values.contains_key("path") {
        values.insert("method".into(), "spiffe".into());
    }
    Ok(values)
}
fn flatten(value: &serde_json::Value, into: &mut Defaults) {
    if let Some(object) = value.as_object() {
        for (key, value) in object {
            if let Some(text) = value.as_str() {
                into.insert(key.clone(), text.into());
            } else {
                flatten(value, into);
            }
        }
    }
}
