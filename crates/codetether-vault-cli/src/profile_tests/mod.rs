//! Exercise actual CLI lifecycle functions in an isolated process and profile.
mod fixture;
mod guided;
mod lifecycle;
mod svid;
mod unified;
mod unified_import;

#[test]
fn native_spiffe_cli_profile_lifecycle() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    if std::env::var_os("CODETETHER_TEST_SPIFFE_CLI_CHILD").is_some() {
        tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(lifecycle::run());
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "profile_tests::native_spiffe_cli_profile_lifecycle",
            "--nocapture",
        ])
        .env("CODETETHER_TEST_SPIFFE_CLI_CHILD", "1")
        .env("CODETETHER_VAULT_CONFIG_DIR", dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for key in [
        "VAULT_AUTH_METHOD",
        "CODETETHER_VAULT_SOURCE",
        "VAULT_ROLE",
        "VAULT_TOKEN",
        "VAULT_SPIFFE_ROLE",
        "VAULT_SPIFFE_SOCKET",
        "SPIFFE_ENDPOINT_SOCKET",
    ] {
        command.env_remove(key);
    }
    let mut child = command.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"fixture-token\n")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
}
