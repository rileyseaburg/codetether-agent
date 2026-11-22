//! Explicit OAuth application configuration; never bundle client credentials.
use anyhow::{Context, Result};

// Deliberately no Debug implementation: this contains application credentials.
pub(crate) struct OAuthClient {
    pub id: String,
    pub secret: String,
}

fn nonempty(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn resolve(
    prefix: &str,
    client_id: Option<&str>,
    client_secret: Option<&str>,
    get: impl Fn(&str) -> Option<String>,
) -> Result<OAuthClient> {
    let id_key = format!("{prefix}_CLIENT_ID");
    let secret_key = format!("{prefix}_CLIENT_SECRET");
    let configured_id = nonempty(get(&id_key).as_deref());
    let id = nonempty(client_id)
        .or_else(|| configured_id.clone())
        .with_context(|| format!("Supply an OAuth client_id or set {id_key}"))?;
    // Never attach a configured application's secret to an unrelated explicit ID.
    let secret = nonempty(client_secret)
        .or_else(|| {
            (configured_id.as_deref() == Some(id.as_str()))
                .then(|| nonempty(get(&secret_key).as_deref()))
                .flatten()
        })
        .with_context(|| {
            format!("Supply a matching OAuth client_secret or set both {id_key} and {secret_key}")
        })?;
    Ok(OAuthClient { id, secret })
}

pub(crate) fn antigravity_client() -> Result<OAuthClient> {
    resolve("ANTIGRAVITY_OAUTH", None, None, |key| {
        std::env::var(key).ok()
    })
}

pub(crate) fn refresh_client(id: Option<&str>, secret: Option<&str>) -> Result<OAuthClient> {
    let antigravity_id = std::env::var("ANTIGRAVITY_OAUTH_CLIENT_ID").ok();
    let prefix = if nonempty(id).is_some() && nonempty(id) == nonempty(antigravity_id.as_deref()) {
        "ANTIGRAVITY_OAUTH"
    } else {
        "GEMINI_CLI_OAUTH"
    };
    resolve(prefix, id, secret, |key| std::env::var(key).ok())
}

#[cfg(test)]
mod tests {
    use super::resolve;

    fn configured(key: &str) -> Option<String> {
        match key {
            "TEST_CLIENT_ID" => Some("configured-id".into()),
            "TEST_CLIENT_SECRET" => Some("configured-secret".into()),
            _ => None,
        }
    }

    #[test]
    fn explicit_vault_or_cache_pair_wins() {
        let client = resolve(
            "TEST",
            Some("explicit-id"),
            Some("explicit-secret"),
            configured,
        )
        .unwrap();
        assert_eq!(client.id, "explicit-id");
        assert_eq!(client.secret, "explicit-secret");
    }

    #[test]
    fn configured_pair_is_used_when_metadata_is_missing() {
        let client = resolve("TEST", None, None, configured).unwrap();
        assert_eq!(client.id, "configured-id");
        assert_eq!(client.secret, "configured-secret");
    }

    #[test]
    fn matching_explicit_id_can_use_configured_secret() {
        assert_eq!(
            resolve("TEST", Some("configured-id"), None, configured)
                .unwrap()
                .secret,
            "configured-secret"
        );
    }

    #[test]
    fn unrelated_client_does_not_receive_configured_secret() {
        let error = resolve("TEST", Some("different-id"), None, configured)
            .err()
            .unwrap()
            .to_string();
        assert!(error.contains("matching OAuth client_secret"));
        assert!(!error.contains("configured-secret"));
        assert!(!error.contains("different-id"));
    }

    #[test]
    fn missing_or_blank_configuration_fails_without_credentials_in_errors() {
        for value in [None, Some(" ")] {
            let error = resolve("TEST", value, None, |_| None)
                .err()
                .unwrap()
                .to_string();
            assert!(error.contains("TEST_CLIENT_ID"));
        }
        assert!(resolve("TEST", Some("id"), Some(" "), |_| None).is_err());
    }
}
