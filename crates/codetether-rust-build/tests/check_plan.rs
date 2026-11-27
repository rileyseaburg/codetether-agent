use codetether_rust_build::{RustAction, RustArgs, plan};

#[test]
fn unqualified_check_covers_workspace_targets_and_features() {
    let input = RustArgs {
        action: RustAction::Check,
        ..Default::default()
    };
    assert_eq!(
        plan(&input).unwrap().args,
        [
            "+stable",
            "check",
            "--workspace",
            "--all-targets",
            "--all-features"
        ]
    );
}

#[test]
fn explicit_cli_selection_is_preserved() {
    let input = RustArgs {
        action: RustAction::Check,
        package: Some("app".into()),
        bin: Some("app".into()),
        ..Default::default()
    };
    assert_eq!(
        plan(&input).unwrap().args,
        ["+stable", "check", "--package", "app", "--bin", "app"]
    );
}
