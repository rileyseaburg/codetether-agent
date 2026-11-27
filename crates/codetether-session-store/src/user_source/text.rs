//! Decode one canonical user record without changing its text or identity.
use super::UserSource;
use anyhow::Result;
use codetether_provider_core::{ContentPart, Message};
use sha2::{Digest, Sha256};

pub(super) fn decode(index: usize, body: &str) -> Result<Option<UserSource>> {
    let (message, _): (Message, serde_json::Value) = serde_json::from_str(body)?;
    let text = message
        .content
        .iter()
        .filter_map(|part| match part {
            ContentPart::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    if text.trim().is_empty()
        || (text
            .trim()
            .starts_with("Continue working toward the active thread goal.")
            && text.contains("<objective>"))
    {
        return Ok(None);
    }
    let text_hash = hex::encode(Sha256::digest(text.as_bytes()));
    Ok(Some(UserSource {
        index,
        text,
        text_hash,
    }))
}
