//! Local test SVID and CLI inputs; no real identity or credentials.
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::json;

pub(super) fn source() -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    let exp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 600;
    let claims = json!({"sub":"spiffe://example.org/agent","aud":"vault","exp":exp});
    std::fs::write(
        file.path(),
        format!(
            "{}.{}.fixture",
            URL_SAFE_NO_PAD.encode(b"{}"),
            URL_SAFE_NO_PAD.encode(claims.to_string())
        ),
    )
    .unwrap();
    file
}

pub(super) fn args(file: &std::path::Path) -> crate::spiffe_args::SpiffeLoginArgs {
    crate::spiffe_args::SpiffeLoginArgs {
        mount: "spiffe".into(),
        role: Some("agent".into()),
        audience: "vault".into(),
        socket: None,
        svid_file: Some(file.into()),
        trust_domain: None,
        spiffe_id: None,
    }
}
