//! Live check: GPT-6.3 Astra over openai-codex using the Vault record.
//!
//! Ignored by default because it calls the real Codex backend with stored
//! credentials. It prints evidence only (backend kind, model ids, booleans,
//! the model's reply) and never prints a credential. Run with:
//! `cargo test -p codetether-provider-codex --test live_vault_gpt_63_astra -- --ignored --nocapture`

mod vault;
mod version_probe;

use codetether_provider_core::{CompletionRequest, ContentPart, Message, Role};
use std::time::Duration;

const MODEL: &str = "gpt-6.3-astra";
const PREVIOUS_PIN: &str = "0.159.1";

fn request() -> CompletionRequest {
    CompletionRequest {
        model: MODEL.to_string(),
        messages: vec![Message {
            role: Role::User,
            content: vec![ContentPart::Text {
                text: "Reply with exactly this text and nothing else: GPT-6.3 Astra reachable"
                    .to_string(),
            }],
        }],
        tools: Vec::new(),
        temperature: None,
        top_p: None,
        max_tokens: None,
        stop: Vec::new(),
    }
}

fn reply_text(response: &codetether_provider_core::CompletionResponse) -> String {
    response
        .message
        .content
        .iter()
        .filter_map(|part| {
            if let ContentPart::Text { text } = part {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[tokio::test]
#[ignore = "live: calls the Codex backend with Vault credentials"]
async fn live_vault_call_gpt_6_3_astra() -> anyhow::Result<()> {
    let manager = codetether_secrets::ensure_secrets_manager()
        .await?
        .expect("Vault is configured (VAULT_ADDR and VAULT_TOKEN)");
    let (provider_id, secrets) = vault::record(manager)
        .await?
        .expect("Vault holds an openai-codex (or codex / chatgpt) record");
    let chatgpt_backend = secrets.api_key.is_none();
    let backend = if chatgpt_backend {
        "chatgpt-codex (OAuth)"
    } else {
        "openai-api-key"
    };
    println!("vault provider key: {provider_id}");
    println!("backend: {backend}");
    println!(
        "stored access token already expired: {}",
        vault::access_token_expired(&secrets)
    );
    let provider = vault::provider(provider_id, &secrets);

    let listed = tokio::time::timeout(Duration::from_secs(60), provider.list_models()).await??;
    let live = codetether_provider_core::codex::model_discovery::discovered();
    let discovery = if live.is_some() {
        "succeeded"
    } else {
        "not cached; offline seed list shown"
    };
    let in_live = live.is_some_and(|models| models.iter().any(|model| model.slug == MODEL));
    let ids: Vec<&str> = listed.iter().map(|model| model.id.as_str()).collect();
    println!("live /models discovery: {discovery}");
    println!("{MODEL} in the live discovery: {in_live}");
    println!("listed models: {ids:?}");

    if chatgpt_backend {
        version_probe::report(manager, provider_id).await?;
    }

    let started = std::time::Instant::now();
    let call = provider.complete(request());
    let response = tokio::time::timeout(Duration::from_secs(180), call).await??;
    let text = reply_text(&response);
    println!(
        "reply from {MODEL} in {:.1}s: {text:?}",
        started.elapsed().as_secs_f32()
    );
    println!(
        "usage: prompt {} completion {} total {}",
        response.usage.prompt_tokens, response.usage.completion_tokens, response.usage.total_tokens
    );
    anyhow::ensure!(
        !text.trim().is_empty(),
        "{MODEL} returned an empty reply (finish_reason {:?})",
        response.finish_reason
    );
    Ok(())
}
