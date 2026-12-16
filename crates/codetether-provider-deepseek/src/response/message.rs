//! DeepSeek only sends the ID and name on the first fragment for an index.
use anyhow::{Result, ensure};
use codetether_provider_core::StreamChunk;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Default, Deserialize)]
pub(super) struct Delta {
    pub content: Option<String>,
    pub reasoning_content: Option<String>,
    pub tool_calls: Option<Vec<ToolDelta>>,
}

#[derive(Deserialize)]
pub(super) struct ToolDelta {
    index: usize,
    id: Option<String>,
    function: Function,
}

#[derive(Deserialize)]
struct Function {
    name: Option<String>,
    arguments: Option<String>,
}

impl ToolDelta {
    pub fn append(
        self,
        ids: &mut HashMap<usize, String>,
        out: &mut Vec<StreamChunk>,
    ) -> Result<()> {
        let index = self.index;
        if let Some(id) = self.id.filter(|s| !s.is_empty()) {
            if let Some(previous) = ids.get(&index) {
                ensure!(previous == &id, "DeepSeek tool ID changed at index {index}");
            } else {
                let name = self.function.name.unwrap_or_default();
                ensure!(
                    !name.is_empty(),
                    "Missing DeepSeek tool name at index {index}"
                );
                ensure!(
                    !ids.values().any(|known| known == &id),
                    "Duplicate DeepSeek tool ID"
                );
                ids.insert(index, id.clone());
                out.push(StreamChunk::ToolCallStart { id, name });
            }
        }
        let id = ids
            .get(&index)
            .ok_or_else(|| anyhow::anyhow!("Missing DeepSeek tool ID at index {index}"))?;
        if let Some(arguments_delta) = self.function.arguments.filter(|s| !s.is_empty()) {
            out.push(StreamChunk::ToolCallDelta {
                id: id.clone(),
                arguments_delta,
            });
        }
        Ok(())
    }
}
