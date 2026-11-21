//! Preserve known supplemental hints; live limits are authoritative.
use super::*;
use crate::discovery::{metadata::convert, wire::Model};

#[test]
fn live_limits_override_known_metadata() {
    let entry: Model = serde_json::from_value(model("gemini-3.1-pro-preview")).unwrap();
    let info = convert(entry, &crate::catalog::models()).unwrap();
    assert_eq!(info.context_window, 1_000_000);
    assert_eq!(info.max_output_tokens, Some(64_000));
    assert_eq!(info.input_cost_per_million, Some(2.0));
    assert!(info.supports_tools);
}

#[test]
fn unknown_methods_are_not_assumed_to_support_chat() {
    let mut entry = model("gemini-future");
    entry
        .as_object_mut()
        .unwrap()
        .remove("supportedGenerationMethods");
    let entry = serde_json::from_value(entry).unwrap();
    assert!(convert(entry, &[]).is_none());
}
