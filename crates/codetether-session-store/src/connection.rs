//! SQLite setup on blocking workers, with short transactions.
use anyhow::{Context, Result};
use rusqlite::Connection;
use std::path::Path;
mod wal;
pub(crate) use wal::retain_wal;
/// Open and upgrade the SQLite database beside a session locator.
/// # Arguments
/// `locator` supplies the parent directory; the database filename is fixed.
/// # Returns
/// A connection with the existing durability, foreign-key and timeout settings.
/// # Errors
/// Path, directory, SQLite, permission or schema-upgrade operations fail.
/// # Examples
/// ```rust,no_run
/// use codetether_session_store::connection::open;
/// # fn example(locator: &std::path::Path) -> anyhow::Result<()> {
/// let result = open(locator)?;
/// # Ok(()) }
/// ```
pub fn open(locator: &Path) -> Result<Connection> {
    crate::coordinator::initialize(locator)?;
    let parent = locator.parent().context("session locator needs a parent")?;
    std::fs::create_dir_all(parent)?;
    let file = parent.join("sessions.sqlite3");
    configured(&file)
}

fn configured(file: &Path) -> Result<Connection> {
    let db = Connection::open(file)?;
    retain_wal(&db)?;
    db.busy_timeout(std::time::Duration::from_secs(5))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o600))?;
    }
    db.pragma_update(None, "foreign_keys", "ON")?;
    db.pragma_update(None, "synchronous", "FULL")?;
    Ok(db)
}

pub(crate) fn writer(file: &Path) -> Result<Connection> {
    let mut db = configured(file)?;
    db.pragma_update(None, "journal_mode", "WAL")?;
    let version: i64 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
    anyhow::ensure!(version <= 3, "session database requires a newer runtime");
    wal::prepare_write(&db, file)?;
    if version < 3 {
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        super::upgrade::run(&tx, version)?;
        tx.pragma_update(None, "user_version", 3)?;
        tx.commit()?;
    }
    Ok(db)
}
