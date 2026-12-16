//! Upstream transport endpoints and the pinned Codex client version.
/// Public OpenAI HTTP API base.
pub const OPENAI_API_URL: &str = "https://api.openai.com/v1";

// `chatgpt.com/backend-api/codex` is not the public OpenAI API. Keep it behind
// an explicit opt-in and prefer `OPENAI_API_KEY`/`api.openai.com` when present.
/// Opt-in ChatGPT Codex HTTP API base.
pub const CHATGPT_CODEX_API_URL: &str = "https://chatgpt.com/backend-api/codex";

/// Public OpenAI Responses WebSocket endpoint.
pub const OPENAI_RESPONSES_WS_URL: &str = "wss://api.openai.com/v1/responses";

/// Opt-in ChatGPT Codex Responses WebSocket endpoint.
pub const CHATGPT_CODEX_RESPONSES_WS_URL: &str = "wss://chatgpt.com/backend-api/codex/responses";

// Latest openai/codex release (rust-v0.177.3, 2026-12-11). The backend gates
// both `/models` listings and `/responses` access on this version: with
// 0.153.3, gpt-6.1-sol was hidden from `/models` and rejected by
// `/responses`; with 0.159.1 it is listed and answers (verified live).
// `gpt-6.3-astra` requires 0.177.0 and first ships in rust-v0.177.3, so the
// pin must stay at or above `GPT_6_3_ASTRA_MIN_CLIENT_VERSION`.
/// Pinned version header expected by the existing ChatGPT backend integration.
pub const CHATGPT_CODEX_CLIENT_VERSION: &str = "0.177.3";

/// Minimum Codex client version that lists and accepts `gpt-6.3-astra`.
///
/// `minimal_client_version` from the bundled catalog in
/// openai/codex@219674a394f68f29af6b2a10225c5bd176c9b74c.
pub const GPT_6_3_ASTRA_MIN_CLIENT_VERSION: &str = "0.177.0";

#[cfg(test)]
#[path = "endpoints_tests.rs"]
mod tests;
