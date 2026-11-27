use std::{
    fs::{self, File, FileTimes},
    time::{Duration, SystemTime},
};
#[test]
fn writebacks_use_time_and_do_not_republish_legacy_proof_labels() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join(".codetether/memory-writeback");
    fs::create_dir_all(&dir).unwrap();
    for i in 0..6 {
        let path = dir.join(format!("z{i}.json"));
        fs::write(&path, r#"[{"level":"live DB","value":"old"}]"#).unwrap();
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_times(
                FileTimes::new().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(10)),
            )
            .unwrap();
    }
    fs::write(
        dir.join("aaa.json"),
        r#"[{"level":"live DB","value":"newest"}]"#,
    )
    .unwrap();
    let result = codetether_evidence_ledger::writeback_read::render(temp.path());
    assert!(result.contains("newest"));
    assert!(!result.contains("[live DB]"));
    assert!(!result.contains("proven deliverables"));
}
