//! Actual compiler coverage for code omitted by ordinary default-member checks.
use codetether_rust_build::{RustAction, RustArgs, run};
use std::{fs, process::Command};

#[tokio::test]
async fn check_catches_nondefault_members_tests_and_optional_features() {
    for (app, other) in [
        ("", "pub fn broken() { missing_function(); }"),
        ("#[cfg(test)] fn broken() { missing_function(); }", ""),
        (
            "#[cfg(feature = \"extra\")] fn broken() { missing_function(); }",
            "",
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("Cargo.toml"),
            "[workspace]\nmembers=['app','other']\ndefault-members=['app']\nresolver='2'\n",
        )
        .unwrap();
        for (name, source) in [("app", app), ("other", other)] {
            let path = dir.path().join(name);
            fs::create_dir_all(path.join("src")).unwrap();
            fs::write(path.join("Cargo.toml"), format!(
                "[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n[features]\nextra=[]\n")).unwrap();
            fs::write(path.join("src/lib.rs"), source).unwrap();
        }
        let ordinary = Command::new("cargo")
            .args(["+stable", "check", "--offline"])
            .current_dir(dir.path())
            .output()
            .unwrap();
        assert!(
            ordinary.status.success(),
            "ordinary check should miss this error"
        );
        assert!(
            run(RustArgs {
                action: RustAction::Check,
                cwd: dir.path().into(),
                ..Default::default()
            })
            .await
            .is_err(),
            "full check must catch the hidden error"
        );
    }
}
