//! Execute `loadCodeAssist` and validate configured GCP project IDs.
use super::types::{ClientMetadata, LoadCodeAssistRequest, LoadCodeAssistResponse, UserData};
use crate::{GeminiCliProvider, headers};
use anyhow::{Context, Result};

pub(crate) fn core_metadata(duet_project: Option<&str>) -> ClientMetadata {
    ClientMetadata {
        ide_type: "ANTIGRAVITY",
        duet_project: duet_project.map(str::to_string),
    }
}

pub(crate) fn resolve_project_id(configured: Option<String>) -> Result<Option<String>> {
    let project = configured
        .filter(|v| !v.trim().is_empty())
        .or_else(|| std::env::var("GOOGLE_CLOUD_PROJECT").ok())
        .or_else(|| std::env::var("GOOGLE_CLOUD_PROJECT_ID").ok())
        .filter(|v| !v.trim().is_empty());
    if let Some(ref pid) = project
        && pid.chars().all(|c| c.is_ascii_digit())
    {
        anyhow::bail!(
            "Invalid numeric Google Cloud Project ID \"{pid}\". Use the string project ID instead."
        );
    }
    Ok(project)
}

pub(crate) async fn load_code_assist(
    provider: &GeminiCliProvider,
    token: &str,
    model: &str,
    project_id: Option<&str>,
) -> Result<LoadCodeAssistResponse> {
    let hdrs = headers::build_headers(token, model)?;
    let req = LoadCodeAssistRequest {
        cloudaicompanion_project: project_id.map(str::to_string),
        metadata: core_metadata(project_id),
    };
    let resp = provider
        .client
        .post(provider.method_url("loadCodeAssist"))
        .headers(hdrs)
        .json(&req)
        .send()
        .await
        .context("Failed to call Gemini CLI loadCodeAssist")?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        anyhow::bail!("Gemini CLI loadCodeAssist failed ({status}): {text}");
    }
    serde_json::from_str(&text).context("Invalid loadCodeAssist JSON response")
}

pub(crate) fn extract_existing(
    res: &LoadCodeAssistResponse,
    project_id: Option<&str>,
) -> Option<UserData> {
    let current = res.current_tier.as_ref()?;
    let pid = res
        .cloudaicompanion_project
        .as_deref()
        .or(project_id)?
        .to_string();
    let tier_id = res
        .paid_tier
        .as_ref()
        .and_then(|t| t.id.clone())
        .or_else(|| current.id.clone())
        .unwrap_or_else(|| "standard-tier".to_string());
    let tier_name = res
        .paid_tier
        .as_ref()
        .and_then(|t| t.name.clone())
        .or_else(|| current.name.clone());
    Some(UserData {
        project_id: pid,
        user_tier: tier_id,
        user_tier_name: tier_name,
    })
}
