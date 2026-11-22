//! Reusing a data directory must not reuse a writer's detached database.
#[cfg(unix)]
#[test]
fn recreated_directory_gets_a_schema_for_readers_and_catalog() {
    use codetether_session_store::{connection, coordinator, metadata};
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("sessions");
    let path = directory.join("session.json");
    drop(connection::open(&path).unwrap());
    // Keep the prior files as evidence, without unlinking an open database.
    std::fs::rename(&directory, root.path().join("previous")).unwrap();
    std::fs::create_dir(&directory).unwrap();
    let db = connection::open(&path).unwrap();
    let count: i64 = db.query_row("SELECT count(*) FROM sessions", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 0);
    coordinator::write(&path, |db| {
        db.execute("INSERT INTO sessions VALUES ('new',1,'{}',0,0)", [])?;
        Ok(())
    }).unwrap();
    let rows = metadata::listing::read(&directory, None, |header, _| Ok(header.to_owned())).unwrap();
    assert_eq!(rows, ["{}"]);
    let previous = rusqlite::Connection::open(root.path().join("previous/sessions.sqlite3")).unwrap();
    let count: i64 = previous.query_row("SELECT count(*) FROM sessions", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 0);
}
