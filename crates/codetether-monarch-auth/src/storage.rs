//! OS-user credential storage. Unix uses private atomic files; others fail closed.

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub(crate) use unix::Store;

#[cfg(not(unix))]
mod unsupported {
    use crate::oauth::Credentials;
    use anyhow::{Result, bail};

    pub(crate) struct Store;
    impl Store {
        pub(crate) fn open() -> Result<Self> {
            bail!("Monarch authentication requires a secure OS credential backend on this platform")
        }
        pub(crate) async fn lock(&self) -> Result<()> { Self::open().map(|_| ()) }
        pub(crate) fn load(&self) -> Result<Option<Credentials>> { Self::open().map(|_| None) }
        pub(crate) fn save(&self, _: &Credentials) -> Result<()> { Self::open().map(|_| ()) }
        pub(crate) fn erase(&self) -> Result<()> { Self::open().map(|_| ()) }
    }
}
#[cfg(not(unix))]
pub(crate) use unsupported::Store;