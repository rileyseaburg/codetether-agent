//! Provider directories shared by project and personal discovery.
const COMMON: &[&str] = &[
    ".codex",
    ".gemini",
    ".cursor",
    ".opencode",
    ".kiro",
    ".windsurf",
    ".cline",
    ".roo",
    ".kilocode",
    ".qwen",
    ".continue",
    ".factory",
    ".augment",
    ".trae",
    ".goose",
    ".pi/agent",
    ".agent",
    ".kilo",
    ".vibe",
    ".junie",
    ".trae-cn",
    ".kode",
    ".amp",
];

pub(super) fn project() -> impl Iterator<Item = &'static str> {
    [".codetether", ".github", ".agents", ".claude", ".copilot"]
        .into_iter()
        .chain(COMMON.iter().copied())
}

pub(super) fn personal() -> impl Iterator<Item = &'static str> {
    [".codetether", ".copilot", ".agents", ".claude", ".github"]
        .into_iter()
        .chain(COMMON.iter().copied())
}
