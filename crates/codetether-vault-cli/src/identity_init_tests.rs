//! Offline file generation and CLI default regression coverage.
use crate::{
    args::Action,
    identity,
    identity_init::{Args, Method},
};
use clap::Parser;
use codetether_secrets::login::{IdentityAuth, IdentityConfig};

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    vault: crate::VaultArgs,
}

#[test]
fn identity_init_defaults_and_method_validation() {
    let cli = Cli::try_parse_from(["vault", "identity", "init"]).unwrap();
    let Some(Action::Identity {
        action: identity::Action::Init(args),
    }) = cli.vault.action
    else {
        panic!("expected init command");
    };
    assert!(matches!(args.method, Method::Device));
    assert_eq!(
        args.file,
        std::path::PathBuf::from("customer-identity.toml")
    );
    assert!(Cli::try_parse_from(["vault", "identity", "init", "--method", "unknown"]).is_err());
}

#[test]
fn identity_init_generates_valid_templates_and_preserves_existing_files() {
    let dir = tempfile::tempdir().unwrap();
    for (name, method) in [
        ("device", Method::Device),
        ("oidc", Method::Oidc),
        ("spiffe", Method::Spiffe),
    ] {
        let path = dir.path().join(format!("{name} identity.toml"));
        let cli = Cli::try_parse_from([
            "vault",
            "identity",
            "init",
            "--method",
            name,
            "--file",
            path.to_str().unwrap(),
        ])
        .unwrap();
        let Some(Action::Identity { action }) = cli.vault.action else {
            panic!("expected identity command")
        };
        identity::execute(action).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("# Public settings only"));
        let config: IdentityConfig = toml::from_str(&text).unwrap();
        config.validate().unwrap();
        assert!(matches!(
            (method, config.auth),
            (Method::Device, IdentityAuth::Device { .. })
                | (Method::Oidc, IdentityAuth::Oidc { .. })
                | (Method::Spiffe, IdentityAuth::Spiffe { .. })
        ));
        assert!(
            super::identity_init::execute(Args {
                method,
                file: path.clone()
            })
            .is_err()
        );
        assert_eq!(std::fs::read_to_string(path).unwrap(), text);
    }
}

#[test]
fn identity_init_rejects_wrong_extension_without_creating_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("identity.json");
    assert!(
        super::identity_init::execute(Args {
            method: Method::Device,
            file: path.clone()
        })
        .is_err()
    );
    assert!(!path.exists());
}
