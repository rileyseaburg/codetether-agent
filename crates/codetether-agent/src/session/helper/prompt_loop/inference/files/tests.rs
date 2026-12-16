use super::*;
use std::fs;

#[test]
fn detects_changes_and_missing_files_without_following_external_paths() {
    let dir = tempfile::tempdir().unwrap();
    let cwd = dir.path();
    fs::write(cwd.join("a"), "one").unwrap();
    let touched = HashSet::from([cwd.join("a"), PathBuf::from("../outside")]);
    let files = capture(cwd, &touched);
    assert_eq!(files.len(), 1);
    assert!(changed(cwd, &files).is_empty());
    fs::write(cwd.join("a"), "two lines").unwrap();
    assert_eq!(changed(cwd, &files), ["a"]);
    fs::remove_file(cwd.join("a")).unwrap();
    assert_eq!(changed(cwd, &files), ["a"]);
}
