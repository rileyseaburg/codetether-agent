//! Targeted single-provider Vault loading for fast single-model CLI runs.
use super::{register, spawn_bedrock_refresh};
use crate::{Registry, fallback_policy};
use anyhow::{Context, Result};
use codetether_bedrock_auth::AwsCredentials;

/// Return ordered Vault secret keys to probe for a requested provider name.
///
/// The exact `provider_name` is always tried first so normal lookups cost a
/// single Vault round-trip; known aliases are returned afterwards as fallbacks.
pub(crate) fn vault_alias_candidates(provider_name: &str) -> Vec<&str> {
    let aliases: &[&str] = match provider_name {
        "unsloth" | "unsloth-studio" | "remote-llm" | "remote_llm" => {
            &["unsloth", "unsloth-studio", "remote-llm", "remote_llm"]
        }
        "qwen4" | "qwen4-local" | "qwen4_local" | "local-qwen4" | "local_qwen4" => &[
            "qwen4",
            "qwen4-local",
            "qwen4_local",
            "local-qwen4",
            "local_qwen4",
        ],
        "zai" | "zhipuai" => &["zai", "zhipuai"],
        "usai" | "usai-gov" | "gsai" => &["usai", "usai-gov", "gsai"],
        "bedrock" | "aws-bedrock" => &["bedrock", "aws-bedrock"],
        "openai-codex" | "codex" | "chatgpt" => &["openai-codex", "codex", "chatgpt"],
        "gemini-cli" | "gemini_cli" | "google-gemini-cli" | "code-assist" => {
            &["gemini-cli", "gemini_cli", "google-gemini-cli", "code-assist"]
        }
        "vertex-glm" | "vertex-ai" | "gcp-glm" => &["vertex-glm", "vertex-ai", "gcp-glm"],
        "vertex-anthropic" | "vertex-claude" | "gcp-anthropic" => {
            &["vertex-anthropic", "vertex-claude", "gcp-anthropic"]
        }
        "glm5" | "glm-5-fp8" | "glm5-vastai" => &["glm5", "glm-5-fp8", "glm5-vastai"],
        _ => &[],
    };

    let mut ordered = Vec::with_capacity(aliases.len().max(1));
    ordered.push(provider_name);
    for &alias in aliases {
        if alias != provider_name {
            ordered.push(alias);
        }
    }
    ordered
}

/// Populate `registry` with only the single provider matching `provider_name`.
///
/// Reads `provider_name` directly from Vault (falling back to known Vault key
/// aliases, then permitted env/AWS fallbacks only if Vault did not satisfy the
/// provider). Avoids listing and constructing every configured Vault provider
/// when the target provider is already known.
///
/// # Arguments
/// * `registry` — Provider collection receiving the targeted provider.
/// * `provider_name` — Provider segment parsed from a `"provider/model"` string.
///
/// # Returns
/// `Ok(true)` if at least one provider was registered, `Ok(false)` if callers
/// should fall back to [`super::populate_from_vault`].
///
/// # Errors
/// Returns Vault authentication or secret-read failures.
///
/// # Examples
/// ```no_run
/// # async fn load<H: codetether_provider_factory::Host>(registry: &mut impl codetether_provider_factory::Registry) -> anyhow::Result<bool> {
/// codetether_provider_factory::vault::populate_single_from_vault::<H>(registry, "unsloth").await
/// # }
/// ```
pub async fn populate_single_from_vault<H: crate::Host>(
    registry: &mut impl Registry,
    provider_name: &str,
) -> Result<bool> {
    let disable_env = fallback_policy::env_fallback_disabled();
    let candidates = vault_alias_candidates(provider_name);

    if let Some(mgr) = codetether_secrets::ensure_secrets_manager().await? {
        let primary = candidates[0];
        let primary_secrets = mgr
            .read_provider_secrets(primary)
            .await
            .with_context(|| format!("Vault provider configuration unreadable for '{primary}'"))?;

        let mut matched_pid: Option<&str> = None;
        if let Some(secrets) = primary_secrets {
            register::provider::<H>(registry, primary.to_string(), Ok(Some(secrets)));
            if registry.len() > 0 {
                matched_pid = Some(primary);
            }
        } else if candidates.len() > 1 {
            let fetches = candidates[1..].iter().copied().map(|pid| async move {
                let secrets = mgr.read_provider_secrets(pid).await;
                (pid, secrets)
            });
            for (pid, secrets) in futures::future::join_all(fetches).await {
                let secrets = secrets
                    .with_context(|| format!("Vault provider configuration unreadable for '{pid}'"))?;
                if secrets.is_some() {
                    register::provider::<H>(registry, pid.to_string(), Ok(secrets));
                    if registry.len() > 0 {
                        matched_pid = Some(pid);
                        break;
                    }
                }
            }
        }

        if let Some(pid) = matched_pid {
            if matches!(pid, "bedrock" | "aws-bedrock") {
                spawn_bedrock_refresh::<H>();
            }
            tracing::info!(
                provider = %pid,
                mode = fallback_policy::registry_mode_label(disable_env),
                "Registered targeted provider from Vault"
            );
            return Ok(true);
        }
    }

    if !disable_env {
        if matches!(provider_name, "bedrock" | "aws-bedrock")
            && let Some(creds) = AwsCredentials::from_environment()
        {
            let region = AwsCredentials::detect_region().unwrap_or_else(|| "us-east-1".into());
            match H::bedrock_with_credentials(creds, region) {
                Ok(p) => {
                    tracing::info!("Registered Bedrock from local AWS credentials");
                    registry.register(p);
                }
                Err(e) => tracing::warn!("Failed to init bedrock: {e}"),
            }
        }
        if registry.len() == 0 {
            crate::environment::register_env_fallbacks::<H>(registry);
        }
    }

    Ok(registry.len() > 0)
}

#[cfg(test)]
mod tests {
    use super::vault_alias_candidates;

    #[test]
    fn alias_candidates_try_requested_name_first() {
        assert_eq!(
            vault_alias_candidates("unsloth"),
            vec!["unsloth", "unsloth-studio", "remote-llm", "remote_llm"]
        );
        assert_eq!(
            vault_alias_candidates("remote-llm"),
            vec!["remote-llm", "unsloth", "unsloth-studio", "remote_llm"]
        );
        assert_eq!(
            vault_alias_candidates("qwen4-local"),
            vec![
                "qwen4-local",
                "qwen4",
                "qwen4_local",
                "local-qwen4",
                "local_qwen4",
            ]
        );
        assert_eq!(vault_alias_candidates("zai"), vec!["zai", "zhipuai"]);
        assert_eq!(vault_alias_candidates("zhipuai"), vec!["zhipuai", "zai"]);
        assert_eq!(vault_alias_candidates("bedrock"), vec!["bedrock", "aws-bedrock"]);
        assert_eq!(vault_alias_candidates("openai"), vec!["openai"]);
    }
}
