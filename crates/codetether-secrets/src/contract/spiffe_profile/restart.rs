//! Isolate startup environment from the parent test runner and developer machine.
#[test]
fn native_spiffe_profile_survives_fresh_runtime_without_env_auth() {
    const CHILD: &str = "CODETETHER_TEST_SAVED_SPIFFE_CHILD";
    if std::env::var_os(CHILD).is_some() {
        tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(super::restart_case::run());
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", "contract::spiffe_profile::restart::native_spiffe_profile_survives_fresh_runtime_without_env_auth", "--nocapture"])
        .env(CHILD, "1").env("CODETETHER_VAULT_CONFIG_DIR", dir.path())
        .env("VAULT_TOKEN", "stale-env-token").env("VAULT_ADDR", "http://127.0.0.1:1");
    for key in [
        "CODETETHER_VAULT_SOURCE",
        "VAULT_ROLE",
        "VAULT_AUTH_METHOD",
        "VAULT_MOUNT",
        "VAULT_SECRETS_PATH",
        "VAULT_SPIFFE_ROLE",
        "VAULT_SPIFFE_SOCKET",
        "SPIFFE_ENDPOINT_SOCKET",
        "VAULT_TOKEN_FILE",
    ] {
        command.env_remove(key);
    }
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
