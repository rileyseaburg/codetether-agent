//! Open the object itself, without a check/open symlink race or blocking on a FIFO.
use crate::Result;
use cap_std::fs::{Dir, File};

pub(crate) fn open(dir: &Dir, name: &str) -> Result<File> {
    #[cfg(unix)]
    {
        crate::snapshot::open_handle::open(dir, std::path::Path::new(name), false)
    }
    #[cfg(windows)]
    {
        use cap_std::fs::{OpenOptions, OpenOptionsExt};
        let mut options = OpenOptions::new();
        options.read(true).custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
        let file = dir.open_with(name, &options)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err(crate::Error::Integrity);
        }
        Ok(file)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (dir, name);
        Err(crate::Error::InvalidInput)
    }
}

// Hash validation still runs after reading: ordinary file mutation is not trusted.
