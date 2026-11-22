//! Offline parsing and saved-method dispatch tests for customer declarations.
use crate::{
    args::{Action, Login, VaultArgs},
    identity_login,
};
use clap::Parser;
use codetether_secrets::login::{IdentityAuth, IdentityConfig};

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    vault: VaultArgs,
}

#[test]
fn unified_identity_commands_and_legacy_login_parse() {
    for args in [
        vec!["vault", "identity", "set", "--file", "customer.toml"],
        vec!["vault", "identity", "show"],
        vec!["vault", "login"],
        vec!["vault", "login", "--no-browser"],
        vec!["vault", "login", "device"],
        vec!["vault", "login", "oidc"],
        vec!["vault", "login", "token", "--stdin"],
    ] {
        assert!(Cli::try_parse_from(args).is_ok());
    }
    let cli = Cli::try_parse_from(["vault", "login", "--no-browser"]).unwrap();
    assert!(matches!(
        cli.vault.action,
        Some(Action::Login {
            method: None,
            no_browser: true
        })
    ));
}

#[test]
fn unified_identity_saved_interactive_methods_roundtrip_without_defaults() {
    for text in [
        r#"{"method":"device","issuer":"https://login.customer.example/realms/customer","client_id":"customer-cli","mount":"customer-jwt","role":"customer-agent"}"#,
        r#"{"method":"oidc","mount":"customer-oidc","role":"customer-agent"}"#,
    ] {
        let auth: IdentityAuth = serde_json::from_str(text).unwrap();
        auth.validate("https://vault.customer.example").unwrap();
        let method = identity_login::method(auth, true);
        match &method {
            Login::Device(args) => {
                assert_eq!(
                    args.issuer,
                    "https://login.customer.example/realms/customer"
                );
                assert_eq!(args.client_id, "customer-cli");
                assert!(args.no_browser);
            }
            Login::Oidc { no_browser, .. } => assert!(*no_browser),
            _ => panic!("wrong saved method"),
        }
        assert_eq!(
            serde_json::to_value(identity_login::declaration(&method).unwrap()).unwrap(),
            serde_json::from_str::<serde_json::Value>(text).unwrap()
        );
    }
}

#[test]
fn unified_identity_rejects_secrets_and_unsafe_endpoints() {
    let valid = serde_json::json!({"address":"https://vault.example.org","auth":{
        "method":"device","issuer":"https://login.example.org","client_id":"cli",
        "mount":"jwt","role":"agent"}});
    for (field, value) in [
        ("issuer", "http://login.example.org"),
        ("issuer", "https://user:password@login.example.org"),
        ("client_id", " "),
        ("role", "admin"),
        ("mount", "../jwt"),
    ] {
        let mut bad = valid.clone();
        bad["auth"][field] = value.into();
        assert!(
            serde_json::from_value::<IdentityConfig>(bad)
                .unwrap()
                .validate()
                .is_err()
        );
    }
    for field in ["client_secret", "token", "refresh_token"] {
        let mut bad = valid.clone();
        bad["auth"][field] = "not-a-real-secret".into();
        assert!(serde_json::from_value::<IdentityConfig>(bad).is_err());
    }
}

#[test]
fn unified_identity_documented_declarations_are_valid_and_strict() {
    let docs = include_str!("../../../docs/customer_identity.md");
    let mut count = 0;
    for block in docs.split("```toml\n").skip(1) {
        let text = block.split("```").next().unwrap();
        let config: IdentityConfig = toml::from_str(text).unwrap();
        config.validate().unwrap();
        count += 1;
        if matches!(&config.auth, IdentityAuth::Spiffe { .. }) {
            let mut value = serde_json::to_value(&config).unwrap();
            value["auth"]["settings"]["source"]["token"] = "not-a-real-token".into();
            assert!(serde_json::from_value::<IdentityConfig>(value).is_err());
        }
        let mut value = serde_json::to_value(config).unwrap();
        value["token"] = "not-a-real-token".into();
        assert!(serde_json::from_value::<IdentityConfig>(value).is_err());
    }
    assert_eq!(count, 3);
}
