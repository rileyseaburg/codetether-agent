//! Regression for fallback-only or rejected catalogs poisoning long-lived consumers.
mod support;
#[test]
fn provider_catalog_recovers_after_login_without_restart() {
    if std::env::var_os("CODETETHER_TEST_CATALOG_RECOVERY").is_some() {
        tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(support::scenario::run());
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "provider_catalog_recovers_after_login_without_restart",
            "--nocapture",
        ])
        .env("CODETETHER_TEST_CATALOG_RECOVERY", "1")
        .env("CODETETHER_VAULT_CONFIG_DIR", dir.path())
        .env("CODETETHER_DISABLE_ENV_FALLBACK", "1");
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
