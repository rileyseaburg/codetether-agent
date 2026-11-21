//! Fields consumed from the native Models API.
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Page {
    #[serde(default)]
    pub models: Vec<Model>,
    #[serde(default)]
    pub next_page_token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Model {
    pub name: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub input_token_limit: usize,
    pub output_token_limit: Option<usize>,
    #[serde(default)]
    pub supported_generation_methods: Vec<String>,
}

// Token limits are provided by the API rather than guessed from model names.
// Unknown fields (including future metadata additions) are ignored by serde.
// A missing models array is valid for an empty page.
// A missing generation-method list does not establish chat compatibility.
