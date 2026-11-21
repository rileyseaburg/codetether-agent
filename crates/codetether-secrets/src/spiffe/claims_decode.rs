//! Base64url JWS payload decoding without echoing raw tokens.

use anyhow::{Result, anyhow, ensure};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum Audience {
    One(String),
    Many(Vec<String>),
}

impl Audience {
    pub(super) fn into_vec(self) -> Vec<String> {
        match self {
            Self::One(value) => vec![value],
            Self::Many(values) => values,
        }
    }
}

#[derive(Deserialize)]
pub(super) struct JwsClaims {
    pub sub: String,
    pub aud: Option<Audience>,
    pub exp: Option<u64>,
}

pub(super) fn decode_jws(token: &str) -> Result<JwsClaims> {
    let mut parts = token.trim().split('.');
    let (Some(header_b64), Some(payload_b64), Some(sig_b64), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(anyhow!("SPIFFE SVID is not a compact three-part JWT"));
    };
    ensure!(
        !header_b64.is_empty() && !payload_b64.is_empty() && !sig_b64.is_empty(),
        "SPIFFE SVID has an empty JWT segment"
    );
    let header_bytes = URL_SAFE_NO_PAD
        .decode(header_b64.trim_end_matches('='))
        .map_err(|_| anyhow!("Invalid SPIFFE SVID header encoding"))?;
    let _: serde_json::Value = serde_json::from_slice(&header_bytes)
        .map_err(|_| anyhow!("Invalid SPIFFE SVID header JSON"))?;
    let payload_bytes = URL_SAFE_NO_PAD
        .decode(payload_b64.trim_end_matches('='))
        .map_err(|_| anyhow!("Invalid SPIFFE SVID payload encoding"))?;
    serde_json::from_slice(&payload_bytes).map_err(|_| anyhow!("Invalid SPIFFE SVID claims JSON"))
}
