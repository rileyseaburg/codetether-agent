//! Compact instructions that preserve project instruction discovery and precedence.
use std::path::Path;

// Allow for the local coding rules and the separate routing identity.
const BASE_BYTES: usize = 260;

pub(super) fn is_qwen4_provider(provider: &str) -> bool {
    matches!(
        provider,
        "qwen4" | "qwen4-local" | "qwen4_local" | "local-qwen4" | "local_qwen4"
    )
}

pub(super) fn qwen4_system_prompt(cwd: &Path) -> String {
    let base = "You are CodeTether. Be concise. Preserve unrelated edits. Never invent results. \
For peers use agent list then message, never scan.";
    let files = codetether_agent_core::builtin::load_all_agents_md(cwd);
    if files.is_empty() {
        return base.to_owned();
    }
    let mut prompt = format!("{base}\nBefore edits or commands read and follow");
    for (_, path) in files {
        let path = path.display().to_string();
        if prompt.len() + 1 + path.len() > BASE_BYTES {
            // Keep complete paths or describe how to find the full chain.
            return format!(
                "{base}\nBefore edits or commands read and follow global and repo AGENTS.md from root to cwd. AGENTS.override.md wins per directory."
            );
        }
        prompt.push('\n');
        prompt.push_str(&path);
    }
    prompt
}
