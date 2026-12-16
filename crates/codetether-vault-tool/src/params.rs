//! Typed and validated Vault tool inputs.
use anyhow::{Result, bail};
use codetether_secrets::ProviderSecrets;
use serde_json::Value;
use std::collections::HashMap;

pub(crate) struct Params {
    pub action: String,
    pub provider: Option<String>,
    pub secrets: ProviderSecrets,
}

pub(crate) fn parse(args: Value) -> Result<Params> {
    let action = string(&args, "action")?.to_owned();
    let provider = args
        .get("provider")
        .and_then(Value::as_str)
        .map(str::to_owned);
    validate_action(&action, provider.as_deref())?;
    Ok(Params {
        action,
        provider,
        secrets: ProviderSecrets {
            api_key: optional_string(&args, "api_key"),
            base_url: optional_string(&args, "base_url"),
            organization: optional_string(&args, "organization"),
            headers: headers(&args),
            extra: args
                .get("extra")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .collect(),
        },
    })
}

fn validate_action(action: &str, provider: Option<&str>) -> Result<()> {
    if !matches!(action, "status" | "list" | "inspect" | "put") {
        bail!("unsupported Vault action: {action}");
    }
    if matches!(action, "inspect" | "put") && !valid_provider(provider) {
        bail!("provider must use letters, digits, dash or underscore for {action}");
    }
    Ok(())
}

fn valid_provider(provider: Option<&str>) -> bool {
    provider.is_some_and(|value| {
        !value.is_empty()
            && value
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
    })
}

fn headers(args: &Value) -> Option<HashMap<String, String>> {
    args.get("headers").and_then(Value::as_object).map(|values| {
        values
            .iter()
            .filter_map(|(key, value)| value.as_str().map(|v| (key.clone(), v.to_owned())))
            .collect()
    })
}

fn optional_string(args: &Value, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn string<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| anyhow::anyhow!("{key} is required"))
}
