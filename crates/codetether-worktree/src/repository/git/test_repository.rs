//! Real local Git fixtures without network access or user hooks.
use std::{path::Path, process::Command};

pub(super) fn git(path: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(path)
        .args([
            "-c",
            "core.hooksPath=",
            "-c",
            "user.name=Storage Test",
            "-c",
            "user.email=storage@example.invalid",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

pub(super) fn history(path: &Path) -> String {
    std::fs::create_dir_all(path).unwrap();
    git(path, &["init", "-b", "main"]);
    git(path, &["config", "uploadpack.allowFilter", "true"]);
    std::fs::write(path.join("obsolete"), "historical payload".repeat(1024)).unwrap();
    git(path, &["add", "."]);
    git(path, &["commit", "-m", "historical blob"]);
    let blob = git(path, &["rev-parse", "HEAD:obsolete"]);
    git(path, &["rm", "obsolete"]);
    std::fs::write(path.join("current"), "current checkout\n").unwrap();
    git(path, &["add", "."]);
    git(path, &["commit", "-m", "current tree"]);
    blob
}
