//! Validate Vault addresses for both external HTTPS and in-cluster Kubernetes DNS.

use anyhow::{Result, ensure};

/// Normalize a Vault server URL for SPIFFE workload authentication.
///
/// Requires `https://`, except `http://` on loopback or Kubernetes cluster-local
/// service DNS (`*.svc.cluster.local`). Rejects credentials, queries, and fragments.
///
/// # Arguments
/// * `value` — Candidate Vault base URL.
///
/// # Returns
/// Normalized base URL without a trailing slash.
///
/// # Errors
/// Returns an error when `value` is malformed, carries credentials, or uses cleartext HTTP off-cluster.
///
/// # Examples
/// ```
/// use codetether_secrets::spiffe::normalize_vault_address;
///
/// assert_eq!(
///     normalize_vault_address("http://vault.vault.svc.cluster.local:8200/").unwrap(),
///     "http://vault.vault.svc.cluster.local:8200"
/// );
/// assert!(normalize_vault_address("http://vault.example:8200").is_err());
/// ```
pub fn normalize_vault_address(value: &str) -> Result<String> {
    if let Ok(normalized) = crate::login::normalize(value) {
        return Ok(normalized);
    }
    let url = reqwest::Url::parse(value).map_err(|_| anyhow::anyhow!("Invalid Vault URL"))?;
    let in_cluster = url
        .host_str()
        .is_some_and(|host| host.to_ascii_lowercase().ends_with(".svc.cluster.local"));
    ensure!(
        url.scheme() == "http" && in_cluster,
        "Vault requires HTTPS (HTTP is allowed only on loopback or *.svc.cluster.local)"
    );
    ensure!(
        url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none(),
        "Vault URL must not contain credentials, a query, or a fragment"
    );
    Ok(url.as_str().trim_end_matches('/').to_owned())
}
