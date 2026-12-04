//! Brave Search API backends: Web Search and LLM Context.
mod config;
mod llm_context;
mod llm_context_map;
mod llm_context_types;
mod vault;
mod vault_extract;
mod web;
mod web_types;

pub(crate) use config::BraveCredentials;
pub use config::{
    BRAVE_API_KEY_ENV, BRAVE_API_URL_ENV, BRAVE_SEARCH_API_KEY_ENV, CODETETHER_BRAVE_API_KEY_ENV,
};
pub(crate) use llm_context::{parse as parse_llm_context, request as request_llm_context};
pub(crate) use vault::resolve;
pub use vault::{BRAVE_VAULT_PROVIDER_ID, BRAVE_VAULT_SECRET_PATH};
pub(crate) use web::{parse as parse_web, request as request_web};
#[cfg(test)]
pub(crate) use {
    config::{DEFAULT_BASE_URL, headers},
    llm_context::url as llm_context_url,
    vault_extract::{
        env_fallback_disabled_from, extract_vault, missing_credentials_for, resolve_with,
    },
    web::url as web_url,
};
