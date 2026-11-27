//! Content-addressed objects cannot be trusted merely because their name matches.
use codetether_review_evidence::{ArtifactStore, Digest};
use std::fs;

#[test]
fn writes_are_idempotent_and_reads_verify_bytes() {
    let root = tempfile::tempdir().unwrap();
    let store = ArtifactStore::open(root.path()).unwrap();
    let id = store.put(b"evidence").unwrap();
    assert_eq!(store.put(b"evidence").unwrap(), id);
    assert_eq!(store.read(id).unwrap(), b"evidence");
    fs::write(root.path().join(id.hex()), b"corruption").unwrap();
    assert!(store.read(id).is_err());
    assert!(store.put(b"evidence").is_err());
    assert_eq!(fs::read(root.path().join(id.hex())).unwrap(), b"corruption");
    assert!(store.read(Digest::of(b"missing")).is_err());
}

#[cfg(unix)]
#[test]
fn symlink_objects_are_rejected_even_with_correct_bytes() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::NamedTempFile::new().unwrap();
    fs::write(outside.path(), b"evidence").unwrap();
    let id = Digest::of(b"evidence");
    symlink(outside.path(), root.path().join(id.hex())).unwrap();
    let store = ArtifactStore::open(root.path()).unwrap();
    assert!(store.read(id).is_err());
    assert!(store.put(b"evidence").is_err());
}
