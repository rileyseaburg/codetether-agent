//! Preserve call provenance while collecting unverified tool-output hints.
use codetether_evidence_core::record::EvidenceRecord;
use codetether_provider_core::{ContentPart, Message, Role};
use std::collections::HashMap;
pub(super) fn collect(messages: &[Message]) -> Vec<EvidenceRecord> {
    let mut calls = HashMap::new();
    let mut records = Vec::new();
    for message in messages {
        for part in &message.content {
            match (message.role, part) {
                (Role::Assistant, ContentPart::ToolCall { id, name, .. }) => {
                    calls.insert(id, name);
                }
                (
                    Role::Tool,
                    ContentPart::ToolResult {
                        tool_call_id,
                        content,
                    },
                ) => {
                    if let Some(name) = calls.remove(tool_call_id) {
                        for mut record in codetether_evidence_core::extract::from_text(content) {
                            record.source_tool = Some(name.clone());
                            record.tool_call_id = Some(tool_call_id.clone());
                            records.push(record);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    records
}
