//! Wire types for `loadCodeAssist` and `onboardUser` matching `gemini-cli`.
use serde::{Deserialize, Serialize};

/// Resolved Code Assist project and tier information.
#[derive(Debug, Clone)]
pub struct UserData {
    pub project_id: String,
    pub user_tier: String,
    pub user_tier_name: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClientMetadata {
    pub ide_type: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duet_project: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LoadCodeAssistRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloudaicompanion_project: Option<String>,
    pub metadata: ClientMetadata,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TierInfo {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub is_default: Option<bool>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IneligibleTier {
    #[serde(default)]
    pub reason_message: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LoadCodeAssistResponse {
    #[serde(default)]
    pub current_tier: Option<TierInfo>,
    #[serde(default)]
    pub paid_tier: Option<TierInfo>,
    #[serde(default)]
    pub allowed_tiers: Vec<TierInfo>,
    #[serde(default)]
    pub ineligible_tiers: Vec<IneligibleTier>,
    #[serde(default)]
    pub cloudaicompanion_project: Option<String>,
}
