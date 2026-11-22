//! Offline tests for guided answers, generated declarations and prompt safety.
mod lifecycle;
mod validation;
pub(crate) use lifecycle::{check_activation, check_confirmation_flow};

use super::{defaults::Defaults, form, persist, prompt::Prompt};
use codetether_secrets::login::{IdentityAuth, IdentityConfig};
use std::io::Cursor;
fn ui(input: &str) -> Prompt<Cursor<&[u8]>, Vec<u8>> {
    Prompt {
        input: Cursor::new(input.as_bytes()),
        output: Vec::new(),
    }
}
#[tokio::test]
async fn guided_setup_collects_all_methods_without_network() {
    for (method, answers) in [
        (
            "device",
            "https://vault.example\ndevice\n\nagent\nhttps://idp.example/realms/team\npublic-client\n",
        ),
        ("oidc", "https://vault.example\noidc\n\nagent\n"),
        (
            "spiffe",
            "https://vault.example\nspiffe\n\nagent\n\n\n/tmp/nonexistent-socket\nno\nexample.org\nspiffe://example.org/agent\n",
        ),
    ] {
        let config = form::collect(&mut ui(answers), &Defaults::new())
            .await
            .unwrap();
        config.validate().unwrap();
        assert_eq!(
            serde_json::to_value(&config).unwrap()["auth"]["method"],
            method
        );
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("customer-identity.toml");
        persist::write(&path, &config).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let loaded: IdentityConfig = toml::from_str(std::str::from_utf8(&bytes).unwrap()).unwrap();
        loaded.validate().unwrap();
        assert!(persist::write(&path, &config).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert!(persist::write(&dir.path().join("wrong.json"), &config).is_err());
    }
}
#[test]
fn guided_setup_prompts_fail_closed() {
    assert!(!ui("\n").confirm("Create?").unwrap());
    assert!(ui("maybe\nyes\n").confirm("Create?").unwrap());
    assert!(ui("").confirm("Create?").is_err());
    assert!(ui("bad\u{1b}value\n").ask("Value", "").is_err());
    assert!(ui(&"x".repeat(4097)).ask("Value", "").is_err());
}
#[tokio::test]
async fn guided_setup_method_switch_discards_saved_role_and_mount() {
    let defaults = Defaults::from([
        ("method".into(), "spiffe".into()),
        ("mount".into(), "old".into()),
        ("role".into(), "old-role".into()),
    ]);
    let config = form::collect(
        &mut ui("https://vault.example\noidc\n\nnew-role\n"),
        &defaults,
    )
    .await
    .unwrap();
    assert!(
        matches!(config.auth, IdentityAuth::Oidc { mount, role } if mount == "oidc" && role == "new-role")
    );
}
