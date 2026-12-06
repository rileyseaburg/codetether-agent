//! Environment fallback and loopback auto-detection for the local Qwen4 server.

use crate::Registry;
use codetether_provider_openai::{QWEN4_DEFAULT_BASE_URL, QWEN4_PROVIDER_NAME};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

fn first_nonempty_env(vars: &[&str]) -> Option<String> {
    vars.iter().find_map(|name| {
        std::env::var(name)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    })
}

fn env_flag(var: &str) -> Option<bool> {
    std::env::var(var)
        .ok()
        .and_then(|value| match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Some(true),
            "0" | "false" | "no" | "off" => Some(false),
            _ => None,
        })
}

fn default_server_listening() -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], 58_090));
    TcpStream::connect_timeout(&addr, Duration::from_millis(50)).is_ok()
}

pub(super) fn register_qwen4(registry: &mut impl Registry) {
    if registry.contains(QWEN4_PROVIDER_NAME) {
        return;
    }

    if env_flag("CODETETHER_QWEN4") == Some(false) {
        return;
    }

    let explicit_url = first_nonempty_env(&[
        "QWEN4_URL",
        "CODETETHER_QWEN4_URL",
        "QWEN4_BASE_URL",
        "CODETETHER_QWEN4_BASE_URL",
    ]);
    let explicit_enable = env_flag("CODETETHER_QWEN4") == Some(true)
        || first_nonempty_env(&["QWEN4_MODEL", "CODETETHER_QWEN4_MODEL"]).is_some();

    let (base_url, source) = if let Some(url) = explicit_url {
        (url, "environment")
    } else if explicit_enable {
        (QWEN4_DEFAULT_BASE_URL.to_string(), "environment")
    } else if default_server_listening() {
        (QWEN4_DEFAULT_BASE_URL.to_string(), "loopback auto-detect")
    } else {
        return;
    };

    let api_key = first_nonempty_env(&["QWEN4_API_KEY", "CODETETHER_QWEN4_API_KEY"]);
    match crate::qwen4::provider(api_key.as_deref(), Some(&base_url)) {
        Ok(provider) => {
            tracing::info!(
                provider = QWEN4_PROVIDER_NAME,
                base_url = %base_url,
                source,
                "Registered local qwen4 provider"
            );
            registry.register(provider);
        }
        Err(error) => {
            tracing::warn!(
                provider = QWEN4_PROVIDER_NAME,
                %error,
                "Failed to init local qwen4 provider"
            );
        }
    }
}
