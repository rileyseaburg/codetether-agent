//! params for web search.
use super::*;

#[derive(Deserialize)]
pub(crate) struct Params {
    pub(crate) query: String,
    #[serde(default = "default_max")]
    pub(crate) max_results: usize,
    #[serde(default)]
    pub(crate) backend: Option<String>,
}

fn default_max() -> usize {
    5
}
