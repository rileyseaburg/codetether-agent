//! Retain small WALs; checkpoint recovered large WALs before another write.
use anyhow::Result;
use rusqlite::Connection;
use std::{io::ErrorKind, path::Path};

/// Readers and schema probes must retain the WAL too: either may close last.
pub(crate) fn retain_wal(db: &Connection) -> Result<()> {
    db.set_db_config(
        rusqlite::config::DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE,
        true,
    )?;
    Ok(())
}

/// A fresh wal-index forgets backfill progress. Above the existing automatic
/// checkpoint threshold, restore that progress so the next writer can reuse
/// pages instead of appending forever. PASSIVE never waits for active readers.
pub(super) fn prepare_write(db: &Connection, path: &Path) -> Result<()> {
    // On a safe WAL reset, discard unused capacity from earlier large writes.
    // Otherwise physical size would keep triggering checkpoints for tiny writes.
    // SQLite retains all active frames, including those pinned by readers.
    db.pragma_update(None, "journal_size_limit", 0_i64)?;

    let mut wal = path.as_os_str().to_os_string();
    wal.push("-wal");
    let size = match std::fs::metadata(wal) {
        Ok(meta) => meta.len(),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    let pages: u64 = db.pragma_query_value(None, "wal_autocheckpoint", |row| row.get(0))?;
    let page_size: u64 = db.pragma_query_value(None, "page_size", |row| row.get(0))?;
    if pages > 0 && size >= 32 + pages * (page_size + 24) {
        let _: (i64, i64, i64) = db.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
    }
    Ok(())
}
