//! Cached writers must not bypass schema upgrades on later opens.
use codetether_session_store::{connection, coordinator};

#[test]
fn reader_upgrades_after_writer_initialization() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("session.json");
    let db = connection::open(&path).unwrap();
    db.execute_batch("INSERT INTO sessions VALUES ('retained',1,'{}',0,0); DROP TABLE events; DROP TABLE constraints; PRAGMA user_version=1;").unwrap();
    drop(db);
    let db = connection::open(&path).unwrap();
    let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
    assert_eq!(version, 3);
    let count: i64 = db.query_row("SELECT count(*) FROM constraints", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 0);
    let header: String = db.query_row("SELECT body FROM events WHERE session_id='retained'", [], |r| r.get(0)).unwrap();
    assert_eq!(header, "{}");
}

#[test]
fn writer_upgrades_after_writer_initialization() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("session.json");
    let db = connection::open(&path).unwrap();
    db.execute_batch("DROP TABLE constraints; PRAGMA user_version=2;").unwrap();
    drop(db);
    coordinator::write(&path, |db| {
        db.execute("DELETE FROM constraints", [])?;
        Ok(())
    }).unwrap();
}
