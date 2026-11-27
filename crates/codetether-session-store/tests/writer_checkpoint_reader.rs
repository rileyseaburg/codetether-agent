//! Size-triggered checkpointing preserves readers and resumes reuse afterward.
use codetether_session_store::{connection, coordinator};
use std::path::Path;

fn append(path: &Path) {
    coordinator::write(path, |db| {
        db.execute_batch("WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<1024) INSERT INTO payloads SELECT zeroblob(4096) FROM n;")?;
        Ok(())
    }).unwrap();
}

#[test]
fn active_reader_keeps_snapshot_while_writes_and_later_reuse_succeed() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("session.json");
    coordinator::write(&path, |db| {
        db.execute_batch("CREATE TABLE payloads(value BLOB); INSERT INTO payloads VALUES(NULL)")?;
        Ok(())
    })
    .unwrap();
    let reader = connection::open(&path).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let count = || {
        reader
            .query_row("SELECT COUNT(*) FROM payloads", [], |r| r.get::<_, i64>(0))
            .unwrap()
    };
    assert_eq!(count(), 1);
    append(&path);
    append(&path);
    assert_eq!(count(), 1, "reader snapshot must survive checkpointing");
    reader.execute_batch("COMMIT").unwrap();
    drop(reader);
    append(&path);
    let wal = root.path().join("sessions.sqlite3-wal");
    let size = std::fs::metadata(&wal).unwrap().len();
    append(&path);
    assert_eq!(std::fs::metadata(wal).unwrap().len(), size);
    let db = connection::open(&path).unwrap();
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM payloads", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        4097
    );
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
}
