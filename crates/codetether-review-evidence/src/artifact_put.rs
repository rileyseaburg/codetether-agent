//! Atomic no-clobber publication of immutable artifact bytes.
use crate::{ArtifactStore, Digest, Error, Result};
use cap_std::fs::OpenOptions;
use ring::rand::{SecureRandom, SystemRandom};
use std::io::Write;

impl ArtifactStore {
    /// Publish immutable bytes under their digest; never repair/overwrite an existing object.
    /// # Arguments
    /// `bytes` is a report or artifact already authorized for storage.
    /// # Returns
    /// Its SHA-256 identity, after verifying the published object.
    /// # Errors
    /// Returns I/O, entropy or integrity errors; corrupt existing objects stay untouched.
    pub fn put(&self, bytes: &[u8]) -> Result<Digest> {
        let id = Digest::of(bytes);
        let mut nonce = [0u8; 16];
        SystemRandom::new()
            .fill(&mut nonce)
            .map_err(|_| Error::Integrity)?;
        let temporary = format!(".pending-{}", Digest::of(&nonce).hex());
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        let mut file = self.dir.open_with(&temporary, &options)?;
        let result = (|| -> Result<()> {
            file.write_all(bytes)?;
            file.sync_all()?;
            match self.dir.hard_link(&temporary, &self.dir, id.hex()) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e.into()),
            }
            self.read(id)?;
            self.dir.open(".")?.sync_all()?;
            Ok(())
        })();
        self.dir.remove_file(&temporary)?;
        result?;
        Ok(id)
    }
}
