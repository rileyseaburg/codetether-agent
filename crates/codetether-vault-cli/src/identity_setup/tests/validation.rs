//! Offline regression tests for enrollment pin and role prompt validation.
use super::ui;
use crate::identity_setup::{pins, role};

const ID: &str = "spiffe://codetether.io/dev/hosts/ubuntu-dev/codetether-agent";

#[test]
fn guided_setup_reprompts_for_observed_domain_and_exact_id() {
    let mut prompt = ui("codetether.run\n\nspiffe://codetether.io/other\n\n");
    let result = pins::collect(&mut prompt, "codetether.io", ID, true).unwrap();
    assert_eq!(result, ("codetether.io".into(), ID.into()));
    let output = String::from_utf8(prompt.output).unwrap();
    assert!(output.contains("enrolled in codetether.io, not codetether.run"));
    assert!(output.contains("not spiffe://codetether.io/other"));
    assert!(output.contains("cancel"));
}

#[test]
fn guided_setup_cannot_relabel_observed_identity_or_accept_eof() {
    let mut prompt = ui("codetether.run\nspiffe://codetether.run/agent\n");
    let error = pins::collect(&mut prompt, "codetether.io", ID, true).unwrap_err();
    assert!(error.to_string().contains("end of input"));
    assert!(pins::collect(&mut ui("\n"), "codetether.io", ID, true).is_err());
}

#[test]
fn guided_setup_manual_pins_must_be_valid_and_consistent() {
    let mut prompt = ui(
        "BAD/DOMAIN\ncodetether.run\ninvalid\nspiffe://codetether.io/agent\nspiffe://codetether.run/agent\n",
    );
    let result = pins::collect(&mut prompt, "", "", false).unwrap();
    assert_eq!(
        result,
        (
            "codetether.run".into(),
            "spiffe://codetether.run/agent".into()
        )
    );
    let output = String::from_utf8(prompt.output).unwrap();
    assert!(output.contains("Invalid SPIFFE trust domain"));
    assert!(output.contains("belongs to codetether.io"));
}

#[test]
fn guided_setup_accepts_observed_defaults() {
    let result = pins::collect(&mut ui("\n\n"), "codetether.io", ID, true).unwrap();
    assert_eq!(result, ("codetether.io".into(), ID.into()));
}

#[test]
fn guided_setup_reprompts_for_invalid_mount_and_admin_roles() {
    let mut prompt = ui("bad/mount\nspiffe\nadmin\nROOT\nsuperadmin\nagent\n");
    let result = role::collect(&mut prompt, "", "").unwrap();
    assert_eq!(result, ("spiffe".into(), "agent".into()));
    let output = String::from_utf8(prompt.output).unwrap();
    assert!(output.contains("Invalid Vault auth mount"));
    assert!(output.contains("never a Vault administrator role"));
    assert!(output.contains("setup does not create one"));
    assert!(role::collect(&mut ui("\nadmin\n"), "spiffe", "").is_err());
}

#[tokio::test]
async fn guided_setup_errors_do_not_recommend_token_login() {
    use clap::Parser;
    #[derive(Parser)]
    struct Cli {
        #[command(flatten)]
        vault: crate::VaultArgs,
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("existing.toml");
    std::fs::write(&path, "unchanged").unwrap();
    let cli = Cli::parse_from([
        "vault",
        "identity",
        "setup",
        "--file",
        path.to_str().unwrap(),
    ]);
    let error = crate::execute(cli.vault).await.unwrap_err();
    let message = format!("{error:#}");
    assert!(message.contains("Guided identity setup failed"));
    assert!(!message.contains("login token"));
    assert_eq!(std::fs::read_to_string(path).unwrap(), "unchanged");
}
