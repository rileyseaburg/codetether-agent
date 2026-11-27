//! Select the system task service without an environment-variable bypass.
use std::path::PathBuf;

/// Storage selected by the administrator's routing file.
///
/// Variants distinguish unconfigured local storage, a remote socket and broken
/// configuration. Invalid configuration is deliberately not local storage.
/// # Examples
/// ```
/// use codetether_task_store_client::Route;
/// assert!(matches!(Route::Local, Route::Local));
/// ```
#[derive(Clone, Debug)]
pub enum Route {
    /// No system routing file is installed.
    Local,
    /// Absolute Unix socket path selected by the administrator.
    Socket(PathBuf),
    /// Configuration could not be read or was invalid.
    Invalid(String),
}
impl Route {
    /// Read `/etc/codetether/task-store.socket`; only absence permits local I/O.
    pub fn configured() -> Self {
        match std::fs::read_to_string("/etc/codetether/task-store.socket") {
            Ok(value) => {
                let path = PathBuf::from(value.trim());
                if path.is_absolute() {
                    Self::Socket(path)
                } else {
                    Self::Invalid("task-store socket must be absolute".into())
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self::Local,
            Err(error) => Self::Invalid(error.to_string()),
        }
    }
}
