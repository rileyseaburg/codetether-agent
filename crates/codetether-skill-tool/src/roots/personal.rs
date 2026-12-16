//! Configurable user locations, including Copilot's comma-separated extra roots.
use super::providers;
use std::{
    env,
    path::{Path, PathBuf},
};

pub(super) fn paths(cwd: &Path) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = dirs::home_dir() {
        for provider in providers::personal() {
            let setting = match provider {
                ".codex" => Some("CODEX_HOME"),
                ".copilot" => Some("COPILOT_HOME"),
                ".claude" => Some("CLAUDE_CONFIG_DIR"),
                _ => None,
            };
            let base = setting
                .and_then(env::var_os)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(provider));
            roots.push(base.join("skills"));
        }
        let config = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home.join(".config"));
        for provider in ["codetether", "opencode", "goose", "amp", "agents"] {
            roots.push(config.join(provider).join("skills"));
        }
        roots.push(home.join(".codeium/windsurf/skills"));
        roots.push(home.join(".gemini/antigravity/skills"));
    }
    roots.extend(super::extra::paths(cwd));
    #[cfg(unix)]
    roots.push("/etc/codex/skills".into());
    roots
}
