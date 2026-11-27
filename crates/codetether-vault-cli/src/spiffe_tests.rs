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
    let Some(Action::Spiffe(inspect_args)) = inspect.vault.action else {
        panic!("expected spiffe inspect");
    };
    assert!(inspect_args.action.is_none());
    assert_eq!(inspect_args.status.socket.as_deref(), Some(sock));

    let status = TestCli::try_parse_from(["vault", "spiffe", "status", "--socket", sock]).unwrap();
    assert!(matches!(
        status.vault.action,
        Some(Action::Spiffe(crate::spiffe_args::SpiffeArgs {
            action: Some(crate::spiffe_args::SpiffeAction::Status(_)),
            ..
        }))
    ));

    let doctor = TestCli::try_parse_from(["vault", "spiffe", "doctor", "--json"]).unwrap();
    assert!(matches!(
        doctor.vault.action,
        Some(Action::Spiffe(crate::spiffe_args::SpiffeArgs {
            action: Some(crate::spiffe_args::SpiffeAction::Doctor(ref d)),
            ..
        })) if d.json
    ));

    let setup =
        TestCli::try_parse_from(["vault", "spiffe", "setup", "--yes", "--systemd"]).unwrap();
    assert!(matches!(
        setup.vault.action,
        Some(Action::Spiffe(crate::spiffe_args::SpiffeArgs {
            action: Some(crate::spiffe_args::SpiffeAction::Setup(ref s)),
            ..
        })) if s.yes && s.systemd
    ));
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
