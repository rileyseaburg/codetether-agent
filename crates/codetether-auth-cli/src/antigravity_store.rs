//! Serialize refreshed accounts without discarding provider configuration.
use codetether_provider_gemini_cli::auth::GeminiCliCredentials;
use codetether_secrets::ProviderSecrets;
use serde_json::json;
use std::collections::HashMap;

pub(super) fn provider_extra(
    creds: GeminiCliCredentials,
    project: Option<String>,
) -> HashMap<String, serde_json::Value> {
    let mut extra = HashMap::new();
    extra.insert("access_token".into(), json!(creds.access_token));
    extra.insert("refresh_token".into(), json!(creds.refresh_token));
    extra.insert("expiry_date".into(), json!(creds.expiry_date));
    extra.insert("token_type".into(), json!(creds.token_type));
    extra.insert("scope".into(), json!(creds.scope));
    extra.insert("client_id".into(), json!(creds.client_id));
    extra.insert("client_secret".into(), json!(creds.client_secret));
    extra.insert("oauth_provider".into(), json!("antigravity"));
    if let Some(project) = project.or(creds.project_id) {
        extra.insert("project_id".into(), json!(project));
    }
    extra
}

pub(super) fn merge(
    mut stored: ProviderSecrets,
    creds: GeminiCliCredentials,
    project: Option<String>,
) -> ProviderSecrets {
    stored.extra.extend(provider_extra(creds, project));
    stored
}

#[cfg(test)]
#[path = "antigravity_store_tests.rs"]
mod tests;
