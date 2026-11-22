//! Isolated Linux XDG environment for real config file reload tests.
#![cfg(target_os = "linux")]
#[path = "support/mcp_reload_case.rs"]
mod reload_case;

#[test]
fn mcp_load_for_workspace_reloads_files_and_enforces_trust() {
    if let Ok(root) = std::env::var("MCP_RELOAD_CHILD") {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(reload_case::run(std::path::Path::new(&root)));
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "mcp_load_for_workspace_reloads_files_and_enforces_trust",
            "--nocapture",
        ])
        .env_clear()
        .env("HOME", root.path())
        .env("XDG_CONFIG_HOME", root.path().join("config"))
        .env("XDG_DATA_HOME", root.path().join("data"))
        .env("CODETETHER_DATA_DIR", root.path().join("data"))
        .env("MCP_RELOAD_CHILD", root.path())
        .status()
        .unwrap();
    assert!(status.success());
}
