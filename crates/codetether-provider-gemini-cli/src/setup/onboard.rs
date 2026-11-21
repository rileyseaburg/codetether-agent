//! Execute `onboardUser` and poll long-running operations until completion.
use super::load_assist::core_metadata;
use super::types::{ClientMetadata, LoadCodeAssistResponse, UserData};
use crate::{GeminiCliProvider, headers};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const FREE_TIER_ID: &str = "free-tier";
const MAX_LRO_POLLS: usize = 12;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OnboardUserRequest {
    tier_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    cloudaicompanion_project: Option<String>,
    metadata: ClientMetadata,
}

#[derive(Deserialize)]
struct LroProject {
    id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LroBody {
    cloudaicompanion_project: Option<LroProject>,
}

#[derive(Deserialize)]
struct LroResponse {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    done: bool,
    #[serde(default)]
    response: Option<LroBody>,
}

pub(crate) async fn onboard_user(
    provider: &GeminiCliProvider,
    token: &str,
    model: &str,
    load_res: &LoadCodeAssistResponse,
    project_id: Option<&str>,
) -> Result<UserData> {
    let tier = load_res
        .allowed_tiers
        .iter()
        .find(|t| t.is_default == Some(true))
        .or_else(|| load_res.allowed_tiers.first());
    let tier_id = tier
        .and_then(|t| t.id.clone())
        .unwrap_or_else(|| "legacy-tier".to_string());
    let tier_name = tier.and_then(|t| t.name.clone());
    let req = if tier_id == FREE_TIER_ID {
        OnboardUserRequest {
            tier_id: tier_id.clone(),
            cloudaicompanion_project: None,
            metadata: core_metadata(None),
        }
    } else {
        OnboardUserRequest {
            tier_id: tier_id.clone(),
            cloudaicompanion_project: project_id.map(str::to_string),
            metadata: core_metadata(project_id),
        }
    };
    let mut lro = post_onboard(provider, token, model, &req).await?;
    for _ in 0..MAX_LRO_POLLS {
        if lro.done {
            break;
        }
        let Some(ref op_name) = lro.name else { break };
        tokio::time::sleep(Duration::from_secs(2)).await;
        lro = get_operation(provider, token, model, op_name).await?;
    }
    let resolved = lro
        .response
        .and_then(|r| r.cloudaicompanion_project)
        .and_then(|p| p.id)
        .or_else(|| project_id.map(str::to_string));
    match resolved {
        Some(pid) => Ok(UserData {
            project_id: pid,
            user_tier: tier_id,
            user_tier_name: tier_name,
        }),
        None => Err(ineligible_or_project_error(load_res)),
    }
}

async fn post_onboard(
    provider: &GeminiCliProvider,
    token: &str,
    model: &str,
    req: &OnboardUserRequest,
) -> Result<LroResponse> {
    let resp = provider
        .client
        .post(provider.method_url("onboardUser"))
        .headers(headers::build_headers(token, model)?)
        .json(req)
        .send()
        .await
        .context("Failed to call Gemini CLI onboardUser")?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        anyhow::bail!("Gemini CLI onboardUser failed ({status}): {text}");
    }
    serde_json::from_str(&text).context("Invalid onboardUser JSON response")
}

async fn get_operation(
    provider: &GeminiCliProvider,
    token: &str,
    model: &str,
    op_name: &str,
) -> Result<LroResponse> {
    let resp = provider
        .client
        .get(provider.operation_url(op_name))
        .headers(headers::build_headers(token, model)?)
        .send()
        .await
        .context("Failed to poll Gemini CLI onboarding operation")?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        anyhow::bail!("Gemini CLI getOperation failed ({status}): {text}");
    }
    serde_json::from_str(&text).context("Invalid getOperation JSON response")
}

fn ineligible_or_project_error(load_res: &LoadCodeAssistResponse) -> anyhow::Error {
    let reasons: Vec<&str> = load_res
        .ineligible_tiers
        .iter()
        .filter_map(|t| t.reason_message.as_deref())
        .collect();
    if !reasons.is_empty() {
        return anyhow::anyhow!("Gemini CLI account ineligible: {}", reasons.join(", "));
    }
    anyhow::anyhow!(
        "This account requires GOOGLE_CLOUD_PROJECT or GOOGLE_CLOUD_PROJECT_ID to be set."
    )
}
