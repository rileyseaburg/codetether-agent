//! Mocked local SPIFFE profile startup and rejection recovery through Vault HTTP.
use super::{fixture::Fixture, response};
use crate::{
    SecretsManager,
    login::{Profile, SavedSpiffe},
    spiffe::SpiffeSource,
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::json;
mod recovery;
mod restart;
mod restart_case;

fn profile(address: &str, file: &std::path::Path) -> Profile {
    Profile {
        address: address.into(),
        token: None,
        identity: None,
        spiffe: Some(SavedSpiffe {
            role: "agent".into(),
            mount: "spiffe".into(),
            audience: "vault".into(),
            source: SpiffeSource::SvidFile(file.into()),
            trust_domain: "example.org".into(),
            spiffe_id: "spiffe://example.org/agent".into(),
        }),
    }
}

fn write_svid(file: &std::path::Path, marker: &str) -> String {
    let exp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 600;
    let claims =
        json!({"sub":"spiffe://example.org/agent", "aud":"vault", "exp":exp, "jti":marker});
    // The trusted-file adapter checks claims; real Vault verifies the signature.
    let svid = format!(
        "{}.{}.fixture",
        URL_SAFE_NO_PAD.encode(b"{}"),
        URL_SAFE_NO_PAD.encode(claims.to_string())
    );
    std::fs::write(file, &svid).unwrap();
    svid
}
