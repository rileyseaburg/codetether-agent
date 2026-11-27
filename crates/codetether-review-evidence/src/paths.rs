//! Conservative lexical normalization before capability-relative filesystem access.
use crate::{Error, Result};
use std::path::{Component, Path, PathBuf};

pub(crate) fn normalize(root: &Path, path: &Path) -> Result<PathBuf> {
    let relative = if path.is_absolute() {
        path.strip_prefix(root).map_err(|_| Error::InvalidInput)?
    } else {
        path
    };
    let mut result = PathBuf::new();
    for part in relative.components() {
        match part {
            Component::CurDir => (),
            Component::Normal(name) => {
                result.push(name);
            }
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(Error::InvalidInput);
            }
        }
    }
    if result.as_os_str().is_empty() || result.to_str().is_none() {
        return Err(Error::InvalidInput);
    }
    Ok(result)
}
