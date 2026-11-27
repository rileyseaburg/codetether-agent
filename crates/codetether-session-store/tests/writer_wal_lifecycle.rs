//! Short-lived connections must not checkpoint on every coordinated operation.
use codetether_session_store::{connection, coordinator, user_source};
use std::path::Path;

fn wal_size(root: &Path) -> u64 {
    std::fs::metadata(root.join("sessions.sqlite3-wal"))
        .expect("committed WAL must survive the last connection closing")
        .len()
}

#[test]
fn writes_and_readers_retain_wal_until_normal_checkpoint() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("session.json");
    coordinator::write(&path, |db| {
        db.execute_batch("CREATE TABLE wal_probe(value INTEGER)")?;
        Ok(())
    })
    .unwrap();
    let initial = wal_size(root.path());
    for value in 0..20 {
        coordinator::write(&path, move |db| {
            assert_eq!(
                db.pragma_query_value(None, "synchronous", |r| r.get::<_, i64>(0))?,
                2
            );
            assert_eq!(
                db.pragma_query_value(None, "wal_autocheckpoint", |r| r.get::<_, i64>(0))?,
                1000
            );
            db.execute("INSERT INTO wal_probe VALUES (?1)", [value])?;
            Ok(())
        })
        .unwrap();
        drop(connection::open(&path).unwrap());
        assert!(user_source::read(&path, "absent").unwrap().is_none());
        assert!(wal_size(root.path()) > initial);
    }
    let db = connection::open(&path).unwrap();
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM wal_probe", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        20
    );
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
}
