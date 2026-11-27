//! Visible selection follows the same order as settings action dispatch.
use codetether_settings_view::{SettingsView, settings_lines};

#[test]
fn goal_is_first_and_each_existing_setting_remains_selectable() {
    let labels = [
        "Session goal",
        "Edit auto-apply",
        "Network access",
        "Slash autocomplete",
        "Worktree isolation",
        "Access mode",
        "Bedrock service tier",
        "Bedrock thinking effort",
        "OpenAI Codex thinking effort",
        "OpenRouter thinking effort",
    ];
    for (selected_settings_index, label) in labels.iter().enumerate() {
        let lines = settings_lines(SettingsView {
            selected_settings_index,
            auto_apply_edits: false,
            allow_network: false,
            slash_autocomplete: true,
            use_worktree: false,
            access_mode: "ask".into(),
            provider_labels: std::array::from_fn(|_| "default".into()),
        });
        let text: Vec<String> = lines.iter().map(ToString::to_string).collect();
        let selected: Vec<_> = text.iter().filter(|line| line.starts_with("> ")).collect();
        assert_eq!(selected.len(), 1);
        assert!(
            selected[0].starts_with(&format!("> {label}:")),
            "{selected:?}"
        );
        assert!(
            text.iter()
                .any(|line| line.contains("Inspect / change status"))
        );
    }
}
