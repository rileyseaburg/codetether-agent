//! Process exit proves retention after every SQLite connection has closed.
use codetether_session_store::connection;
use std::process::Command;
#[path = "writer_wal_process_support/mod.rs"]
mod support;

#[test]
fn committed_wal_survives_last_close_and_process_exit() {
    let root = tempfile::tempdir().unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "wal_retention_child"])
        .env("CT_WAL_RETENTION_ROOT", root.path())
        .status()
        .unwrap();
    assert!(status.success());
    let wal = root.path().join("sessions.sqlite3-wal");
    let size = std::fs::metadata(&wal)
        .expect("committed WAL retained after exit")
        .len();
    assert!(size > 32);
    let db = connection::open(&root.path().join("s.json")).unwrap();
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM retention_probe", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    drop(db);
    assert_eq!(std::fs::metadata(wal).unwrap().len(), size);
}

#[test]
fn wal_retention_child() {
    let Some(root) = std::env::var_os("CT_WAL_RETENTION_ROOT") else {
        return;
    };
    support::write_and_close(std::path::Path::new(&root));
}
