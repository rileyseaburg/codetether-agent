//! Opt-in live verification of the Unsloth Studio provider using Vault credentials.
//! Credentials remain in memory and are never printed or persisted.

use codetether_bedrock_auth::AwsCredentials;
use codetether_provider_core::{CompletionRequest, ContentPart, Message, Provider, Role};
use std::sync::Arc;

type Built = anyhow::Result<Arc<dyn Provider>>;

struct DummyHost;

impl codetether_provider_factory::Host for DummyHost {
    async fn ensure_bedrock_fresh() {}
    fn bedrock_with_credentials(_: AwsCredentials, _: String) -> Built {
        unreachable!()
    }
    fn bedrock_with_region(_: String, _: String) -> Built {
        unreachable!()
    }
    fn local_cuda_new(_: String) -> Built {
        unreachable!()
    }
    fn local_cuda_with_paths(_: String, _: String, _: Option<String>, _: Option<String>) -> Built {
        unreachable!()
    }
    fn copilot_new(_: String) -> Built {
        unreachable!()
    }
    fn copilot_with_base_url(_: String, _: String, _: &str) -> Built {
        unreachable!()
    }
    fn copilot_enterprise(_: String, _: String) -> Built {
        unreachable!()
    }
}

#[test]
#[ignore = "requires configured Vault login and live Unsloth endpoint"]
fn unsloth_vault_live_discovery_and_stream() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mgr = codetether_secrets::ensure_secrets_manager()
            .await
            .expect("Vault manager initialization")
            .expect("Vault must be configured for live Unsloth check");

        let configured = mgr
            .list_configured_providers()
            .await
            .expect("list Vault providers");
        let matched = ["unsloth", "unsloth-studio", "remote-llm", "remote_llm"]
            .into_iter()
            .find(|candidate| configured.iter().any(|id| id == candidate));

        let Some(provider_id) = matched else {
            panic!(
                "No Unsloth Vault entry found among configured providers: {:?}",
                configured
            );
        };
        println!("Found Vault provider entry: {provider_id}");

        let secrets = mgr
            .read_provider_secrets(provider_id)
            .await
            .expect("read Vault provider secrets")
            .expect("Vault secret payload missing");
        println!(
            "Vault entry has api_key={} base_url={:?}",
            secrets.api_key.as_deref().is_some_and(|k| !k.trim().is_empty()),
            secrets.base_url
        );

        let provider = codetether_provider_factory::dispatch::<DummyHost>(provider_id, &secrets)
            .expect("codetether_provider_factory::dispatch returned None for Unsloth Vault entry");
        assert_eq!(provider.name(), "unsloth");

        let models = provider
            .list_models()
            .await
            .expect("Unsloth /v1/models discovery");
        println!(
            "Discovered {} models; first 5: {:?}",
            models.len(),
            models.iter().take(5).map(|m| &m.id).collect::<Vec<_>>()
        );

        let model_id = models
            .first()
            .map(|m| m.id.clone())
            .unwrap_or_else(|| "default".to_string());
        println!("Testing completion with model: {model_id}");

        let request = CompletionRequest {
            model: model_id,
            messages: vec![Message {
                role: Role::User,
                content: vec![ContentPart::Text {
                    text: "Reply with OK.".to_string(),
                }],
            }],
            tools: Vec::new(),
            temperature: Some(0.0),
            top_p: None,
            max_tokens: Some(64),
            stop: Vec::new(),
        };

        let response = provider
            .complete(request)
            .await
            .expect("Unsloth completion");
        let text: String = response
            .message
            .content
            .iter()
            .filter_map(|part| match part {
                ContentPart::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        println!(
            "Completion succeeded: finish_reason={:?}, usage={:?}, text={text:?}",
            response.finish_reason, response.usage
        );
        assert!(
            !text.trim().is_empty(),
            "expected non-empty output from Unsloth completion"
        );
    });
}
