//! Real Git index state is deliberately irrelevant to byte manifests.
use codetether_review_evidence::{DependencyKnowledge::Complete, Manifest};
use std::{fs, process::Command};

#[test]
fn staged_then_dirty_and_untracked_dependencies_are_both_hashed() {
    let root = tempfile::tempdir().unwrap();
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(root.path())
                .status()
                .unwrap()
                .success()
        );
    };
    git(&["init", "-q"]);
    fs::write(root.path().join("tracked"), "initial").unwrap();
    git(&["add", "tracked"]);
    fs::write(root.path().join("untracked"), "first").unwrap();
    let selected = ["tracked".into(), "untracked".into()];
    let before = Manifest::capture(root.path(), &selected, Complete).unwrap();
    fs::write(root.path().join("tracked"), "dirty").unwrap();
    let dirty = Manifest::capture(root.path(), &selected, Complete).unwrap();
    assert_ne!(before.digest().unwrap(), dirty.digest().unwrap());
    fs::write(root.path().join("untracked"), "second").unwrap();
    let untracked = Manifest::capture(root.path(), &selected, Complete).unwrap();
    assert_ne!(dirty.digest().unwrap(), untracked.digest().unwrap());
}
