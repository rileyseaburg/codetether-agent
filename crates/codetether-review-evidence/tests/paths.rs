use codetether_review_evidence::{DependencyKnowledge::Complete, Manifest};
use std::fs;

#[test]
fn traversal_absolute_escape_nonfiles_and_missing_inputs_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::NamedTempFile::new().unwrap();
    for path in [
        "../escape".into(),
        outside.path().to_path_buf(),
        "missing".into(),
        ".".into(),
    ] {
        assert!(Manifest::capture(root.path(), &[path], Complete).is_err());
    }
    fs::write(root.path().join("file"), "same").unwrap();
    let relative = Manifest::capture(root.path(), &["file".into()], Complete).unwrap();
    let absolute = Manifest::capture(root.path(), &[root.path().join("file")], Complete).unwrap();
    assert_eq!(relative, absolute);
}

#[cfg(unix)]
#[test]
fn symlink_escapes_fail_and_in_root_retargeting_invalidates_manifest() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::NamedTempFile::new().unwrap();
    symlink(outside.path(), root.path().join("escape")).unwrap();
    assert!(Manifest::capture(root.path(), &["escape".into()], Complete).is_err());
    fs::write(root.path().join("one"), "same").unwrap();
    fs::write(root.path().join("two"), "same").unwrap();
    symlink("one", root.path().join("alias")).unwrap();
    let before = Manifest::capture(root.path(), &["alias".into()], Complete).unwrap();
    fs::remove_file(root.path().join("alias")).unwrap();
    symlink("two", root.path().join("alias")).unwrap();
    assert!(!before.unchanged().unwrap());
}
