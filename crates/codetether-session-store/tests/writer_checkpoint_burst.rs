//! Retained capacity must not checkpoint every small write after a large burst.
use codetether_session_store::{connection, coordinator};
use std::io::Read;

#[test]
fn small_writes_after_large_burst_do_not_restart_wal_each_time() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("session.json");
    coordinator::write(&path, |db| {
        db.execute_batch(
            "CREATE TABLE payloads(value BLOB);
            WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<1024)
            INSERT INTO payloads SELECT zeroblob(4096) FROM n;",
        )?;
        Ok(())
    })
    .unwrap();
    let mut generations = Vec::new();
    for _ in 0..12 {
        let wal = root.path().join("sessions.sqlite3-wal");
        let generation = coordinator::write(&path, move |db| {
            db.execute("INSERT INTO payloads VALUES(NULL)", [])?;
            let mut header = [0; 32];
            std::fs::File::open(wal)?.read_exact(&mut header)?;
            Ok(header[12..24].to_vec())
        })
        .unwrap();
        generations.push(generation);
    }
    assert!(
        generations.windows(2).all(|pair| pair[0] == pair[1]),
        "small writes restarted/checkpointed WAL repeatedly: {generations:?}"
    );
    let db = connection::open(&path).unwrap();
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM payloads", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1036
    );
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
}
