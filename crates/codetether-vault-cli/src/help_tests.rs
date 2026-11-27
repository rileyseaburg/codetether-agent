//! Offline regression coverage for the actual Clap help rendering paths.
use clap::{Parser, error::ErrorKind};

#[derive(Debug, Parser)]
struct Cli {
    #[command(flatten)]
    vault: crate::VaultArgs,
}

#[test]
fn unified_identity_help_explains_workflow_and_trust() {
    for path in [
        vec![],
        vec!["login"],
        vec!["identity"],
        vec!["identity", "setup"],
        vec!["identity", "init"],
        vec!["identity", "set"],
        vec!["identity", "show"],
    ] {
        for flag in ["--help", "-h"] {
            let mut args = vec!["vault"];
            args.extend(path.iter().copied());
            args.push(flag);
            let error = Cli::try_parse_from(args).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::DisplayHelp);
            let text = error.to_string();
            for expected in [
                "codetether vault identity setup",
                "Existing login is preserved if authentication fails",
                "identity init --method device",
                "Existing files are never overwritten",
                "Generation is offline",
                "identity set --file customer-identity.toml",
                "identity show",
                "Bare 'vault login' reuses the saved method",
                "vault login --no-browser",
                "device:",
                "oidc:",
                "spiffe:",
                "issuer = \"https://login.customer.example/realms/customer\"",
                "client_id",
                "trust_domain",
                "absolute path",
                "64 KiB",
                "clears old credentials",
                "Invalid imports preserve the profile",
                "does not authenticate or enroll",
                "never prints a stored token",
                "CODETETHER_VAULT_SOURCE=env",
                "Declaring an issuer does not make Vault trust it",
                "configure issuer/signing keys, audiences, role bindings and policies",
                "codetether vault spiffe doctor",
                "codetether vault spiffe setup",
                "docs/customer_identity.md",
            ] {
                assert!(
                    text.contains(expected),
                    "{path:?} {flag} missing {expected:?}: {text}"
                );
            }
        }
    }
}

#[test]
fn spiffe_help_explains_doctor_setup_and_reboot_recovery() {
    for path in [
        vec!["spiffe"],
        vec!["spiffe", "status"],
        vec!["spiffe", "doctor"],
        vec!["spiffe", "setup"],
    ] {
        for flag in ["--help", "-h"] {
            let mut args = vec!["vault"];
            args.extend(path.iter().copied());
            args.push(flag);
            let error = Cli::try_parse_from(args).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::DisplayHelp);
            let text = error.to_string();
            for expected in [
                "codetether vault spiffe doctor",
                "codetether vault spiffe setup",
                "Connection refused",
                "systemd --user",
                "no separate script needed",
                "docs/vault_spiffe.md",
            ] {
                assert!(
                    text.contains(expected),
                    "{path:?} {flag} missing {expected:?}: {text}"
                );
            }
        }
    }
}
