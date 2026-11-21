//! Parse and validate canonical `spiffe://<trust-domain>/<path>` identifiers.

use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};

/// Validated SPIFFE workload identifier decomposed into trust domain and path.
///
/// # Examples
///
/// ```
/// use codetether_secrets::spiffe::parse_spiffe_id;
///
/// let id = parse_spiffe_id("spiffe://codetether.io/ns/a2a-system/sa/worker").unwrap();
/// assert_eq!(id.trust_domain, "codetether.io");
/// assert_eq!(id.path, "/ns/a2a-system/sa/worker");
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SpiffeIdentity {
    /// Full canonical `spiffe://` URI.
    pub spiffe_id: String,
    /// Validated lowercase trust domain (for example `codetether.io`).
    pub trust_domain: String,
    /// Leading-slash workload path within the trust domain.
    pub path: String,
}

/// Validate a SPIFFE trust domain identifier.
///
/// # Arguments
/// * `domain` — Candidate trust domain name without scheme or slash.
///
/// # Returns
/// Normalized trust domain string.
///
/// # Errors
/// Returns an error when `domain` is empty, oversized, or contains invalid characters.
///
/// # Examples
/// ```
/// use codetether_secrets::spiffe::validate_trust_domain;
///
/// assert_eq!(validate_trust_domain("codetether.io").unwrap(), "codetether.io");
/// assert!(validate_trust_domain("BAD/DOMAIN").is_err());
/// ```
pub fn validate_trust_domain(domain: &str) -> Result<String> {
    let domain = domain.trim();
    ensure!(
        !domain.is_empty()
            && domain.len() <= 255
            && domain.bytes().all(|b| b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'.' | b'-' | b'_')),
        "Invalid SPIFFE trust domain"
    );
    Ok(domain.to_owned())
}

/// Parse and validate a `spiffe://<trust-domain>/<path>` URI.
///
/// # Arguments
/// * `value` — Candidate SPIFFE ID URI.
///
/// # Returns
/// Parsed [`SpiffeIdentity`] with validated trust domain and path segments.
///
/// # Errors
/// Returns an error when `value` lacks `spiffe://`, a valid trust domain, or a clean workload path.
///
/// # Examples
/// ```
/// use codetether_secrets::spiffe::parse_spiffe_id;
///
/// assert!(parse_spiffe_id("spiffe://codetether.io/worker/pool").is_ok());
/// assert!(parse_spiffe_id("spiffe://codetether.io/").is_err());
/// assert!(parse_spiffe_id("spiffe://codetether.io/a/../b").is_err());
/// ```
pub fn parse_spiffe_id(value: &str) -> Result<SpiffeIdentity> {
    let value = value.trim();
    let Some(rest) = value.strip_prefix("spiffe://") else {
        bail!("SPIFFE ID must start with spiffe://");
    };
    let Some((domain, raw_path)) = rest.split_once('/') else {
        bail!("SPIFFE ID must include a workload path");
    };
    let trust_domain = validate_trust_domain(domain)?;
    ensure!(
        !raw_path.is_empty()
            && !raw_path.ends_with('/')
            && !raw_path.contains(['?', '#'])
            && raw_path
                .split('/')
                .all(|seg| !seg.is_empty() && seg != "." && seg != ".."),
        "Invalid SPIFFE workload path"
    );
    Ok(SpiffeIdentity {
        spiffe_id: value.to_owned(),
        trust_domain,
        path: format!("/{raw_path}"),
    })
}
