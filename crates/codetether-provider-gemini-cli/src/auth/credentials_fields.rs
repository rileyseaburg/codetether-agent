//! Reconstruct a grant from the provider fields persisted by authentication.
use super::GeminiCliCredentials;
use serde_json::Value;
use std::collections::HashMap;

impl GeminiCliCredentials {
    /// Decode provider-store fields using the same rules as the provider factory.
    ///
    /// # Arguments
    /// * `fields` - Stored OAuth and project fields, excluding unrelated configuration.
    /// * `api_key` - Legacy access-token field, used only if access_token is absent.
    /// # Returns
    /// Credentials with blank string fields omitted and the matching client pair retained.
    /// # Examples
    /// ```
    /// use codetether_provider_gemini_cli::GeminiCliCredentials;
    /// use std::collections::HashMap;
    /// let creds = GeminiCliCredentials::from_provider_fields(&HashMap::new(), Some("token"));
    /// assert_eq!(creds.access_token.as_deref(), Some("token"));
    /// ```
    pub fn from_provider_fields(fields: &HashMap<String, Value>, api_key: Option<&str>) -> Self {
        let string = |key: &str| {
            fields
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        };
        Self {
            access_token: string("access_token").or_else(|| {
                api_key
                    .filter(|key| !key.trim().is_empty())
                    .map(str::to_owned)
            }),
            refresh_token: string("refresh_token"),
            expiry_date: fields.get("expiry_date").and_then(Value::as_u64),
            token_type: string("token_type"),
            scope: string("scope"),
            project_id: string("project_id").or_else(|| string("cloudaicompanion_project")),
            client_id: string("client_id"),
            client_secret: string("client_secret"),
        }
    }
}
