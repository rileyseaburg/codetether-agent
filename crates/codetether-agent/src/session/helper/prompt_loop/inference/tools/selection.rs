//! Keep a bounded, deterministic set of recently activated specialist schemas.
use codetether_provider_core::ToolDefinition;
const SPECIALISTS: usize = 6;

pub(super) fn automatic(base: &[ToolDefinition]) -> bool {
    base.iter().any(|t| t.name == "list_tools")
        && std::env::var("CODETETHER_TOOL_PROFILE").map_or(true, |value| value.trim().is_empty())
}

pub(super) fn extras(base: &[ToolDefinition], advertised: &[ToolDefinition]) -> Vec<String> {
    let mut extra = Vec::new();
    for tool in advertised.iter().rev() {
        let name = &tool.name;
        if name != "write_stdin"
            && !base.iter().any(|item| item.name == *name)
            && !extra.contains(name)
        {
            extra.push(name.clone());
        }
        if extra.len() == SPECIALISTS {
            break;
        }
    }
    extra.reverse();
    extra
}

pub(super) fn available(all: &[ToolDefinition], names: &[String]) -> Vec<ToolDefinition> {
    let mut result = Vec::new();
    for name in names.iter().take(SPECIALISTS + 2) {
        if let Some(tool) = all.iter().find(|tool| tool.name == *name)
            && !result.iter().any(|t: &ToolDefinition| t.name == *name)
        {
            result.push(tool.clone());
        }
    }
    result
}

#[cfg(test)]
mod tests;
