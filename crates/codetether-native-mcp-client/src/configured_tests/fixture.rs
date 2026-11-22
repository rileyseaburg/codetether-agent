//! Isolated config and project directories for MCP runtime tests.
use codetether_config::{AccessMode, Config, ProjectTrustStore};
use std::{ffi::OsString, path::PathBuf};

pub(super) struct Fixture {
    _temp: tempfile::TempDir,
    pub root: PathBuf,
    previous: Vec<(&'static str, Option<OsString>)>,
}
impl Fixture {
    pub fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("workspace");
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::create_dir_all(root.join(".codetether")).unwrap();
        let mut previous = Vec::new();
        for (key, path) in [
            ("XDG_CONFIG_HOME", temp.path().join("config")),
            ("CODETETHER_DATA_DIR", temp.path().join("data")),
        ] {
            previous.push((key, std::env::var_os(key)));
            unsafe {
                std::env::set_var(key, path);
            }
        }
        Config::apply_process_access_mode_override(Some(AccessMode::Full));
        ProjectTrustStore::for_workspace(&root)
            .unwrap()
            .trust()
            .unwrap();
        std::fs::write(
            root.join("server with spaces.cjs"),
            include_str!("fixture.cjs"),
        )
        .unwrap();
        Self {
            _temp: temp,
            root,
            previous,
        }
    }
}
#[path = "fixture_cleanup.rs"]
mod cleanup;
#[path = "fixture_config.rs"]
mod config;
