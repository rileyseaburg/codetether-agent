//! schema for web search.
use super::*;

pub(super) fn parameters() -> Value {
    json!({
        "type": "object",
        "properties": {
            "query": {"type": "string", "description": "Search query"},
            "max_results": {"type": "integer", "default": 5, "description": "Max results to return"},
            "backend": {
                "type": "string",
                "enum": ["auto", "searxng", "brave", "brave-llm-context", "duckduckgo", "bing"],
                "description": "Optional search backend override (defaults to CODETETHER_WEBSEARCH_BACKEND or auto)"
            }
        },
        "required": ["query"]
    })
}
