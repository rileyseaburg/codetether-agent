use super::{is_extension_refusal, validate};

#[test]
fn detects_observed_workspace_and_calendar_refusals() {
    let workspace = "I can't use Workspace because required Gmail settings are off. \
                     Turn on these settings to continue.";
    let calendar = "I can't use Google Calendar because required Gmail settings are off. \
                    Turn on these settings to continue.";
    assert!(is_extension_refusal(workspace));
    assert!(is_extension_refusal(calendar));
    assert!(validate(workspace, &[]).is_err());
    assert!(validate(calendar, &[]).is_err());
}

#[test]
fn detects_cannot_variant_for_gmail_and_drive() {
    let gmail = "I cannot use Gmail because required Gmail settings are off.";
    let drive = "I can't use Google Drive because the Workspace extension is turned off.";
    assert!(is_extension_refusal(gmail));
    assert!(is_extension_refusal(drive));
}

#[test]
fn ignores_normal_coding_answers_and_valid_tool_turns() {
    assert!(!is_extension_refusal(
        "I can't use Workspace in Cargo.toml without a members array."
    ));
    assert!(!is_extension_refusal(
        "The workspace build succeeded with 0 errors."
    ));
    let calls = vec![("exec_command".to_string(), r#"{"cmd":"pwd"}"#.to_string())];
    assert!(
        validate(
            "I can't use Workspace because required Gmail settings are off.",
            &calls
        )
        .is_ok()
    );
}
