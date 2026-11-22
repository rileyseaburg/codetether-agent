//! Private owned directories, no-follow files, durable rename, and process locks.

use crate::oauth::Credentials;
use anyhow::{Result, anyhow, ensure};
use fs2::FileExt;
use std::{fs::{self, File, OpenOptions}, io::{Read, Write}, os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt}, path::{Path, PathBuf}, time::Duration};

pub(crate) struct Store { directory: PathBuf }

fn storage_error() -> anyhow::Error { anyhow!("Monarch credential storage is unavailable or insecure") }

fn private_directory(path: &Path) -> Result<()> {
    match fs::DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => (),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => (),
        Err(_) => return Err(storage_error()),
    }
    let metadata = fs::symlink_metadata(path).map_err(|_| storage_error())?;
    // SAFETY: geteuid has no preconditions or memory effects.
    ensure!(metadata.is_dir() && metadata.uid() == unsafe { libc::geteuid() }
        && metadata.mode() & 0o077 == 0, "Monarch credential directory must be owned by this user with mode 0700");
    Ok(())
}

fn open_file(path: &Path, create: bool) -> std::io::Result<File> {
    OpenOptions::new().read(true).write(create).create(create).truncate(false)
        .mode(0o600).custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK).open(path)
}

fn check_file(file: &File) -> Result<()> {
    let metadata = file.metadata().map_err(|_| storage_error())?;
    // SAFETY: geteuid has no preconditions or memory effects.
    ensure!(metadata.is_file() && metadata.uid() == unsafe { libc::geteuid() }
        && metadata.mode() & 0o777 == 0o600 && metadata.nlink() == 1,
        "Monarch credential file must be private, owned by this user, and mode 0600");
    Ok(())
}

impl Store {
    pub(crate) fn open() -> Result<Self> {
        let config = dirs::config_dir().ok_or_else(storage_error)?;
        ensure!(config.is_absolute(), "OS configuration directory must be absolute");
        fs::create_dir_all(&config).map_err(|_| storage_error())?;
        // Do not follow a replaced config root, or trust a root writable by others.
        let metadata = fs::symlink_metadata(&config).map_err(|_| storage_error())?;
        // SAFETY: geteuid has no preconditions or memory effects.
        ensure!(metadata.is_dir() && metadata.uid() == unsafe { libc::geteuid() }
            && metadata.mode() & 0o022 == 0, "OS configuration directory is insecure");
        // A dedicated sibling avoids relying on permissions of existing generic
        // CodeTether directories. Never use a workspace-local .codetether folder.
        let directory = config.join("codetether-monarch");
        private_directory(&directory)?;
        Ok(Self { directory })
    }

    pub(crate) async fn lock(&self) -> Result<File> {
        let file = open_file(&self.directory.join("credentials.lock"), true).map_err(|_| storage_error())?;
        check_file(&file)?;
        tokio::time::timeout(Duration::from_secs(15), async {
            loop {
                match file.try_lock_exclusive() {
                    Ok(()) => return Ok(()),
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => tokio::time::sleep(Duration::from_millis(50)).await,
                    Err(_) => return Err(storage_error()),
                }
            }
        }).await.map_err(|_| anyhow!("Another Monarch authentication operation is active; retry shortly"))??;
        // Dropping this file releases the OS lock even on cancellation/panic.
        Ok(file)
    }

    pub(crate) fn load(&self) -> Result<Option<Credentials>> {
        let file = match open_file(&self.directory.join("credentials.json"), false) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(storage_error()),
        };
        check_file(&file)?;
        let mut bytes = Vec::new();
        file.take(131_073).read_to_end(&mut bytes).map_err(|_| storage_error())?;
        ensure!(bytes.len() <= 131_072, "Monarch credential file exceeds size limit");
        let credentials: Credentials = serde_json::from_slice(&bytes).map_err(|_| anyhow!("Invalid Monarch credential file; run logout-monarch then login-monarch"))?;
        credentials.validate()?;
        Ok(Some(credentials))
    }

    pub(crate) fn save(&self, credentials: &Credentials) -> Result<()> {
        credentials.validate()?;
        private_directory(&self.directory)?;
        let mut temporary = tempfile::NamedTempFile::new_in(&self.directory).map_err(|_| storage_error())?;
        check_file(temporary.as_file())?;
        let bytes = serde_json::to_vec(credentials).map_err(|_| storage_error())?;
        temporary.write_all(&bytes).map_err(|_| storage_error())?;
        temporary.as_file().sync_all().map_err(|_| storage_error())?;
        temporary.persist(self.directory.join("credentials.json")).map_err(|_| storage_error())?;
        self.sync_directory()
    }

    pub(crate) fn erase(&self) -> Result<()> {
        match fs::remove_file(self.directory.join("credentials.json")) {
            Ok(()) => self.sync_directory(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(storage_error()),
        }
        // Keep the lock inode: unlinking it would permit split-brain lock owners.
    }

    fn sync_directory(&self) -> Result<()> {
        File::open(&self.directory).and_then(|file| file.sync_all()).map_err(|_| storage_error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn fixture() -> Credentials {
        Credentials { client_id: "test-client".into(), access_token: "test-access".into(), refresh_token: Some("test-refresh".into()), expires_at: 1234, scope: "mcp:read".into() }
    }

    #[tokio::test]
    async fn private_atomic_round_trip_and_lock_serialization() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("auth");
        private_directory(&directory).unwrap();
        let store = Store { directory: directory.clone() };
        assert!(store.load().unwrap().is_none());
        let lock = store.lock().await.unwrap();
        let competing = open_file(&directory.join("credentials.lock"), true).unwrap();
        assert!(competing.try_lock_exclusive().is_err());
        store.save(&fixture()).unwrap();
        assert_eq!(fs::metadata(directory.join("credentials.json")).unwrap().mode() & 0o777, 0o600);
        assert_eq!(fs::metadata(&directory).unwrap().mode() & 0o777, 0o700);
        assert_eq!(store.load().unwrap().unwrap().refresh_token.as_deref(), Some("test-refresh"));
        let mut replacement = fixture();
        replacement.refresh_token = Some("rotated-refresh".into());
        store.save(&replacement).unwrap();
        assert_eq!(store.load().unwrap().unwrap().refresh_token.as_deref(), Some("rotated-refresh"));
        store.erase().unwrap();
        assert!(store.load().unwrap().is_none());
        assert!(competing.try_lock_exclusive().is_err());
        drop(lock);
        competing.try_lock_exclusive().unwrap();
    }

    #[test]
    fn rejects_symlinks_loose_permissions_hardlinks_and_secret_errors() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("auth");
        private_directory(&directory).unwrap();
        let store = Store { directory: directory.clone() };
        store.save(&fixture()).unwrap();
        let path = directory.join("credentials.json");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(store.load().is_err());
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        fs::hard_link(&path, directory.join("other")).unwrap();
        assert!(store.load().is_err());
        fs::remove_file(directory.join("other")).unwrap();
        fs::write(&path, "sensitive-invalid-json").unwrap();
        assert!(!store.load().err().unwrap().to_string().contains("sensitive-invalid-json"));
        fs::remove_file(&path).unwrap();
        symlink(temp.path().join("outside"), &path).unwrap();
        assert!(store.load().is_err());
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(store.save(&fixture()).is_err());
    }
}