//! `User-Agent` formatting matching the Antigravity CLI (`agy`).
use crate::config::DEFAULT_CLI_VERSION;

fn go_os() -> &'static str {
    match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    }
}

fn go_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        other => other,
    }
}

/// Build the `User-Agent` string using the exact format from Antigravity CLI.
///
/// # Examples
/// ```rust
/// let ua = codetether_provider_gemini_cli::headers::build_user_agent("gemini-3.8-flash-medium");
/// assert!(ua.starts_with("antigravity/cli/"));
/// ```
pub fn build_user_agent(_model: &str) -> String {
    let version = std::env::var("GEMINI_CLI_VERSION")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_CLI_VERSION.to_string());
    format_user_agent(&version)
}

pub(crate) fn format_user_agent(version: &str) -> String {
    let os_type = go_os();
    let arch = go_arch();
    format!(
        "antigravity/cli/{version} (aidev_client; os_type={os_type}; arch={arch}; cl=1026970498; auth_method=consumer)"
    )
}
