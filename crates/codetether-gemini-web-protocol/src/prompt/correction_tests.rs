use super::{correction, retry_after_extension_refusal};
use crate::prompt::retry::RESERVE_BYTES;

const OBSERVED_REFUSAL: &str = "I can't use Workspace because required Gmail settings are off. \
                                Turn on these settings to continue.";

#[test]
fn refusal_retry_appends_suffix_within_reservation() {
    let original = "User: list the files";
    let corrected = retry_after_extension_refusal(original);
    assert!(corrected.starts_with(&format!("{original}\n")));
    assert!(corrected.len() <= original.len() + RESERVE_BYTES);
    assert!(corrected.ends_with("rules and then stop."));
}

#[test]
fn refusal_retry_names_no_app_or_extension() {
    let suffix = retry_after_extension_refusal("");
    let lower = suffix.to_ascii_lowercase();
    for word in [
        "workspace",
        "calendar",
        "gmail",
        "drive",
        "docs",
        "google",
        "extension",
        "email",
        "schedule",
        "available_tools",
        "keep",
        "tasks",
    ] {
        assert!(
            !lower.contains(word),
            "suffix must not mention {word}: {suffix}"
        );
    }
    assert!(lower.starts_with("\nsystem: "));
    assert!(lower.contains("do not repeat it"));
    assert!(lower.contains("listed tools"));
    assert!(lower.contains("gemini_web_tool_protocol"));
}

#[test]
fn refusal_suffix_cannot_inject_protocol_tags() {
    // Fixed text today; keeps a future edit from adding real tags.
    let suffix = retry_after_extension_refusal("");
    assert!(!suffix.contains('<'));
    assert!(!suffix.contains('>'));
}

#[test]
fn correction_routes_extension_refusal_to_extension_free_retry() {
    let routed = correction(
        "User: hi",
        OBSERVED_REFUSAL,
        "response triggered a built-in Google extension",
    );
    assert_eq!(routed, retry_after_extension_refusal("User: hi"));
}

#[test]
fn correction_keeps_generic_retry_for_other_invalid_responses() {
    let generic = correction(
        "User: hi",
        "I am calling the list tool now",
        "no parseable tool call",
    );
    assert!(generic.contains("Previous response rejected"));
    assert!(generic.contains("no parseable tool call"));
    assert!(!generic.contains("canned refusal"));
}
