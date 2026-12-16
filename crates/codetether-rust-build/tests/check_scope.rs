//! Actual compiler coverage for code omitted by ordinary default-member checks.
use codetether_rust_build::{RustAction, RustArgs, run};
use std::{fs, process::Command};

#[tokio::test]
async fn check_covers_other_members_and_tests_but_leaves_optional_backends_off() {
    for (app, other, should_fail) in [
        ("", "pub fn broken() { missing_function(); }", true),
        ("#[cfg(test)] fn broken() { missing_function(); }", "", true),
        (
            "#[cfg(feature = \"extra\")] fn broken() { missing_function(); }",
            "",
            false,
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
        assert_eq!(
            run(RustArgs {
                action: RustAction::Check,
                cwd: dir.path().into(),
                ..Default::default()
            })
            .await
            .is_err(),
            should_fail,
            "unexpected result for app={app:?}, other={other:?}"
        );
    }
}
