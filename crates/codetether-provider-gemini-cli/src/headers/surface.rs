//! Surface detection matching `packages/core/src/utils/surface.ts` in `gemini-cli`.

/// Default surface identifier when no IDE or CI environment is detected.
pub const SURFACE_NOT_SET: &str = "terminal";

/// Detect the execution surface following `gemini-cli` precedence.
///
/// 1. `GEMINI_CLI_SURFACE`
/// 2. `SURFACE`
/// 3. `vscode` when `TERM_PROGRAM=vscode` or `VSCODE_PID` is set
/// 4. `GitHub` when `GITHUB_SHA` is set
/// 5. `"terminal"`
///
/// # Examples
/// ```rust
/// let s = codetether_provider_gemini_cli::headers::determine_surface();
/// assert!(!s.is_empty());
/// ```
pub fn determine_surface() -> String {
    for key in ["GEMINI_CLI_SURFACE", "SURFACE"] {
        if let Ok(val) = std::env::var(key)
            && !val.trim().is_empty()
        {
            return val;
        }
    }
    if std::env::var("TERM_PROGRAM").ok().as_deref() == Some("vscode")
        || std::env::var("VSCODE_PID").is_ok()
    {
        return "vscode".to_string();
    }
    if std::env::var("GITHUB_SHA").is_ok() {
        return "GitHub".to_string();
    }
    SURFACE_NOT_SET.to_string()
}
