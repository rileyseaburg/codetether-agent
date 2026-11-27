//! Quiesce the worker before closing the last explicit reader.
use codetether_session_store::{connection, coordinator, user_source};
use fs2::FileExt;
use std::path::Path;

pub fn write_and_close(root: &Path) {
    let path = root.join("s.json");
    coordinator::write(&path, |db| {
        db.execute_batch(
            "CREATE TABLE retention_probe(value); INSERT INTO retention_probe VALUES(42)",
        )?;
        Ok(())
    })
    .unwrap();
    // The worker releases this lock only after dropping its SQLite connection.
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(root.join("sessions.sqlite3.writer.lock"))
        .unwrap();
    lock.lock_exclusive().unwrap();
    drop(connection::open(&path).unwrap());
    assert!(user_source::read(&path, "absent").unwrap().is_none());
    assert!(
        std::fs::metadata(root.join("sessions.sqlite3-wal"))
            .unwrap()
            .len()
            > 32
    );
    FileExt::unlock(&lock).unwrap();
}
