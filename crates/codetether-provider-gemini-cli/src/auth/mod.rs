//! OAuth2 grants, native cache loading, and token refresh for Gemini CLI.
//!
//! Use [`AntigravityOAuthClient`] with trusted application configuration for
//! browser login or native-cache import. [`GeminiCliCredentials`] carries the
//! resulting user grant and matching application pair across process restarts.
mod antigravity;
mod antigravity_cache;
mod antigravity_client;
mod antigravity_exchange;
mod antigravity_response;
mod antigravity_url;
mod credentials;
mod credentials_fields;
mod credentials_impl;
mod load;
mod refresh;
mod token;

pub use antigravity::{
    authorization_url as antigravity_authorization_url, exchange_code as exchange_antigravity_code,
    pkce_pair as antigravity_pkce, prompt_authorization_code, save_jetski,
    state as antigravity_state,
};
pub use antigravity_client::AntigravityOAuthClient;
pub use credentials::GeminiCliCredentials;
pub use load::{
    default_creds_path, load_antigravity_cache, load_from_env_or_cache, load_from_file,
    save_to_file,
};

#[cfg(test)]
mod antigravity_cache_tests;
#[cfg(test)]
mod antigravity_roundtrip_tests;
#[cfg(test)]
mod antigravity_tests;
#[cfg(test)]
mod test_http;
