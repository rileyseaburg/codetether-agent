//! Retaining the WAL must not disable its normal size-triggered checkpoint.
use codetether_session_store::{connection, coordinator};

#[test]
fn automatic_checkpoints_reuse_the_wal_after_large_commits() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("session.json");
    coordinator::write(&path, |db| {
        db.execute_batch("CREATE TABLE payloads(value BLOB)")?;
        Ok(())
    })
    .unwrap();
    let mut sizes = Vec::new();
    for _ in 0..3 {
        coordinator::write(&path, |db| {
            assert_eq!(
                db.pragma_query_value(None, "wal_autocheckpoint", |r| r.get::<_, i64>(0))?,
                1000
            );
            db.execute_batch(
                "WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<1024)
                 INSERT INTO payloads SELECT zeroblob(4096) FROM n;",
            )?;
            Ok(())
        })
        .unwrap();
        sizes.push(
            std::fs::metadata(root.path().join("sessions.sqlite3-wal"))
                .unwrap()
                .len(),
        );
    }
    assert!(
        sizes[0] > 4_096_000,
        "each commit must exceed the checkpoint threshold"
    );
    assert!(
        sizes[2] < sizes[0] * 2,
        "the WAL grew instead of reusing checkpointed pages: {sizes:?}"
    );
    let db = connection::open(&path).unwrap();
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM payloads", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        3072
    );
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
}
