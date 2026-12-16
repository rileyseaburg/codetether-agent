//! RFC 9449 DPoP proof verification and RFC 7638 JWK SHA-256 thumbprint computation.

use super::replay::ReplayCache;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use jsonwebtoken::jwk::{AlgorithmParameters, Jwk};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

const ALLOWED_DPOP_ALGS: &[Algorithm] = &[
    Algorithm::ES256,
    Algorithm::ES384,
    Algorithm::RS256,
    Algorithm::PS256,
];

#[derive(Debug, Deserialize)]
struct DpopClaims {
    jti: String,
    htm: String,
    htu: String,
    iat: i64,
    #[serde(default)]
    ath: Option<String>,
}

/// Verified DPoP proof metadata.
#[derive(Debug, Clone)]
pub struct VerifiedDpopProof {
    /// RFC 7638 SHA-256 JWK thumbprint (base64url, no padding).
    pub jkt: String,
}

/// Compute the canonical RFC 7638 SHA-256 JWK thumbprint for a public EC or RSA JWK.
pub fn jwk_thumbprint(jwk: &Jwk) -> Result<String, &'static str> {
    let canonical = match &jwk.algorithm {
        AlgorithmParameters::EllipticCurve(ec) => {
            let crv = serde_json::to_string(&ec.curve).map_err(|_| "jwk_crv_invalid")?;
            let x = serde_json::to_string(&ec.x).map_err(|_| "jwk_x_invalid")?;
            let y = serde_json::to_string(&ec.y).map_err(|_| "jwk_y_invalid")?;
            format!(r#"{{"crv":{crv},"kty":"EC","x":{x},"y":{y}}}"#)
        }
        AlgorithmParameters::RSA(rsa) => {
            let e = serde_json::to_string(&rsa.e).map_err(|_| "jwk_e_invalid")?;
            let n = serde_json::to_string(&rsa.n).map_err(|_| "jwk_n_invalid")?;
            format!(r#"{{"e":{e},"kty":"RSA","n":{n}}}"#)
        }
        _ => return Err("unsupported_dpop_jwk_type"),
    };
    let hash = Sha256::digest(canonical.as_bytes());
    Ok(URL_SAFE_NO_PAD.encode(hash))
}

/// Compute RFC 9449 `ath` (base64url-encoded SHA-256 of the ASCII access token).
pub fn access_token_hash(access_token: &str) -> String {
    let hash = Sha256::digest(access_token.as_bytes());
    URL_SAFE_NO_PAD.encode(hash)
}

/// Verify an RFC 9449 DPoP proof JWT against the HTTP method, canonical external
/// URI (`htu`), access token (`ath`), freshness window, and replay cache.
pub fn verify_dpop_proof(
    proof_jwt: &str,
    expected_htm: &str,
    expected_htu: &str,
    access_token: &str,
    max_age_secs: u64,
    replay: &ReplayCache,
) -> Result<VerifiedDpopProof, &'static str> {
    let header = decode_header(proof_jwt).map_err(|_| "dpop_invalid_header")?;

    let typ = header.typ.as_deref().unwrap_or_default();
    if !typ.eq_ignore_ascii_case("dpop+jwt") {
        return Err("dpop_invalid_typ");
    }

    if !ALLOWED_DPOP_ALGS.contains(&header.alg) {
        return Err("dpop_disallowed_alg");
    }

    let jwk = header.jwk.as_ref().ok_or("dpop_missing_jwk")?;
    let jkt = jwk_thumbprint(jwk)?;

    let decoding_key = DecodingKey::from_jwk(jwk).map_err(|_| "dpop_invalid_jwk")?;
    let mut validation = Validation::new(header.alg);
    validation.validate_exp = false;
    validation.validate_nbf = false;
    validation.validate_aud = false;
    validation.required_spec_claims.clear();

    let token_data =
        decode::<DpopClaims>(proof_jwt, &decoding_key, &validation).map_err(|_| "dpop_bad_sig")?;
    let claims = token_data.claims;

    if claims.jti.trim().is_empty() {
        return Err("dpop_missing_jti");
    }
    if !claims.htm.eq_ignore_ascii_case(expected_htm) {
        return Err("dpop_htm_mismatch");
    }
    if normalize_htu(&claims.htu) != normalize_htu(expected_htu) {
        return Err("dpop_htu_mismatch");
    }

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "clock_error")?
        .as_secs() as i64;
    let max_age = max_age_secs as i64;
    if (now - claims.iat).abs() > max_age {
        return Err("dpop_iat_out_of_window");
    }

    let expected_ath = access_token_hash(access_token);
    if claims.ath.as_deref() != Some(expected_ath.as_str()) {
        return Err("dpop_ath_mismatch");
    }

    if !replay.check_and_record(&jkt, &claims.jti) {
        return Err("dpop_replayed_jti");
    }

    Ok(VerifiedDpopProof { jkt })
}

/// Strip query and fragment components from a URI per RFC 9449 Section 4.2.
fn normalize_htu(uri: &str) -> &str {
    let without_fragment = uri.split('#').next().unwrap_or(uri);
    without_fragment
        .split('?')
        .next()
        .unwrap_or(without_fragment)
}
