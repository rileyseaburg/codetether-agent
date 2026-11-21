//! Dynamic model discovery via `:fetchAvailableModels`.
use crate::{GeminiCliProvider, headers};
use anyhow::{Context, Result};
use codetether_provider_core::ModelInfo;
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Deserialize, Default)]
struct AvailableModelsResponse {
    #[serde(default)]
    models: BTreeMap<String, AvailableModel>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct AvailableModel {
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    max_tokens: Option<usize>,
    #[serde(default)]
    max_output_tokens: Option<usize>,
}

pub(crate) async fn fetch_available_models(provider: &GeminiCliProvider) -> Result<Vec<ModelInfo>> {
    let token = provider.valid_access_token().await?;
    let user_data = provider
        .ensure_user_data(&token, "gemini-3.8-flash-medium")
        .await?;
    let hdrs = headers::build_headers(&token, "gemini-3.8-flash-medium")?;
    let resp = provider
        .client
        .post(provider.method_url("fetchAvailableModels"))
        .headers(hdrs)
        .json(&json!({ "project": user_data.project_id }))
        .send()
        .await
        .context("Failed to call fetchAvailableModels")?;
    if !resp.status().is_success() {
        anyhow::bail!("fetchAvailableModels failed ({})", resp.status());
    }
    let parsed: AvailableModelsResponse = resp.json().await?;
    let models: Vec<ModelInfo> = parsed
        .models
        .into_iter()
        .filter(|(id, m)| m.display_name.is_some() && !id.ends_with("-disabled"))
        .map(|(id, m)| ModelInfo {
            name: m.display_name.unwrap_or_else(|| id.clone()),
            id,
            provider: "gemini-cli".to_string(),
            context_window: m.max_tokens.unwrap_or(1_048_576),
            max_output_tokens: Some(m.max_output_tokens.unwrap_or(65_536)),
            supports_vision: true,
            supports_tools: true,
            supports_streaming: true,
            input_cost_per_million: Some(0.0),
            output_cost_per_million: Some(0.0),
        })
        .collect();
    if models.is_empty() {
        anyhow::bail!("fetchAvailableModels returned no displayable models");
    }
    Ok(models)
}
