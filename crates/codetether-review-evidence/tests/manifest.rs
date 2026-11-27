//! Selection normalizes names, but content changes always invalidate evidence.
use codetether_review_evidence::{DependencyKnowledge::Complete, Manifest};
use std::{fs, path::PathBuf};

#[test]
fn dirty_and_untracked_selected_bytes_change_the_manifest() {
    let root = tempfile::tempdir().unwrap();
    let paths = vec![PathBuf::from("tracked.rs"), PathBuf::from("untracked.txt")];
    fs::write(root.path().join(&paths[0]), "first tracked bytes").unwrap();
    fs::write(root.path().join(&paths[1]), "first untracked bytes").unwrap();
    let before = Manifest::capture(root.path(), &paths, Complete).unwrap();
    fs::write(root.path().join(&paths[0]), "dirty tracked bytes").unwrap();
    let dirty = Manifest::capture(root.path(), &paths, Complete).unwrap();
    assert_ne!(before, dirty);
    fs::write(root.path().join(&paths[1]), "changed untracked bytes").unwrap();
    assert_ne!(
        dirty,
        Manifest::capture(root.path(), &paths, Complete).unwrap()
    );
}

#[test]
fn normalized_selection_is_order_independent() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), "a").unwrap();
    fs::write(root.path().join("b"), "b").unwrap();
    let left = Manifest::capture(root.path(), &["./a".into(), "b".into()], Complete).unwrap();
    let right =
        Manifest::capture(root.path(), &["b".into(), "a".into(), "a".into()], Complete).unwrap();
    assert_eq!(left, right);
}
