//! Isolated global initialization without using developer credentials.
mod scenario;
#[test]
fn provider_discovery_recovers_after_saved_login_changes_without_restart() {
    const CHILD: &str = "CODETETHER_TEST_SAVED_RECOVERY";
    if std::env::var_os(CHILD).is_some() {
        tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(scenario::run());
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", "contract::saved_recovery::provider_discovery_recovers_after_saved_login_changes_without_restart", "--nocapture"])
        .env(CHILD, "1").env("CODETETHER_VAULT_CONFIG_DIR", dir.path());
    for (key, _) in std::env::vars_os() {
        if key.to_str().is_some_and(|key| {
            key.starts_with("VAULT_")
                || key.starts_with("SPIFFE_")
                || key == "CODETETHER_VAULT_SOURCE"
        }) {
            command.env_remove(key);
        }
    }
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
