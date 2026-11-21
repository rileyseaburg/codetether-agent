//! Fixture-backed discovery regression tests; no Google credentials required.
use crate::{GoogleProvider, Provider};
use serde_json::{Value, json};
mod errors;
mod metadata;
mod pagination;
mod server;

fn model(id: &str) -> Value {
    json!({
        "name": format!("models/{id}"), "displayName": "New Gemini",
        "inputTokenLimit": 1_000_000, "outputTokenLimit": 64_000,
        "supportedGenerationMethods": ["generateContent", "countTokens"]
    })
}

fn provider() -> GoogleProvider {
    GoogleProvider {
        client: reqwest::Client::builder().no_proxy().build().unwrap(),
        api_key: "fixture-key".into(),
    }
}
