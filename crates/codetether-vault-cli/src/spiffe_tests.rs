//! Argument parsing and workload source classification tests for SPIFFE CLI.

use crate::args::{Action, Login, VaultArgs};
use clap::Parser;

#[derive(Parser)]
struct TestCli {
    #[command(flatten)]
    vault: VaultArgs,
}

#[test]
fn parses_spiffe_login_and_spire_sync_inspection_commands() {
    let sock = "unix:///spiffe-workload-api/spire-agent.sock";
    let login = TestCli::try_parse_from([
        "vault",
        "login",
        "spiffe",
        "--role",
        "worker",
        "--socket",
        sock,
        "--trust-domain",
        "codetether.io",
    ])
    .unwrap();
    let Some(Action::Login {
        method: Some(Login::Spiffe(args)),
        ..
    }) = login.vault.action
    else {
        panic!("expected spiffe login");
    };
    assert_eq!(
        (args.mount.as_str(), args.audience.as_str()),
        ("spiffe", "vault")
    );
    assert_eq!(args.role.as_deref(), Some("worker"));
    assert_eq!(args.trust_domain.as_deref(), Some("codetether.io"));
    let inspect = TestCli::try_parse_from(["vault", "spiffe", "--socket", sock]).unwrap();
    assert!(matches!(inspect.vault.action, Some(Action::Spiffe(_))));
}

#[test]
fn classifies_workload_auth_methods_precisely() {
    use crate::status::workload_source;
    assert_eq!(
        workload_source(Some("spiffe"), Some("worker")),
        Some("spiffe")
    );
    assert_eq!(workload_source(Some("approle"), None), Some("approle"));
    assert_eq!(workload_source(None, Some("worker")), Some("kubernetes"));
    assert_eq!(workload_source(None, Some("  ")), None);
}
