//! Copilot Responses API transport.

use crate::*;

pub(super) async fn execute(
    provider: &CopilotProvider,
    request: &CompletionRequest,
) -> Result<CompletionResponse> {
    let (is_agent, has_vision) = (CopilotProvider::is_agent_initiated(&request.messages), CopilotProvider::has_vision_input(&request.messages));
    let response = provider
        .client
        .post(format!("{}/responses", provider.base_url))
        .header("Authorization", format!("Bearer {}", provider.token))
        .header("Content-Type", "application/json")
        .header("Openai-Intent", "conversation-edits")
        .header("User-Agent", &provider.user_agent)
        .header("X-Initiator", if is_agent { "agent" } else { "user" })
        .header("Copilot-Stream-Request", "true")
        .json(&super::body::build(request));
    let response = if has_vision {
        response.header("Copilot-Vision-Request", "true")
    } else {
        response
    }
    .send()
    .await
    .context("Failed to send Copilot Responses request")?;
    let text = crate::transport::read::read(response).await?;
    let decoded: Value = serde_json::from_str(&text).context("Failed to parse Copilot Responses payload")?;
    super::decode::completion(decoded)
}
