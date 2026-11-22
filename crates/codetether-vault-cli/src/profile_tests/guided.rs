//! Test the wizard's confirmation and activation path with a loopback Vault.
use codetether_secrets::login::{self, IdentityAuth, IdentityConfig, Profile};
pub(super) async fn run(address: &str) {
    let mut old = Profile::without_token("https://old.example".into());
    old.token = Some("old-fixture-token".into());
    login::save(&old).unwrap();
    let file = super::svid::source();
    let mut config = IdentityConfig {
        address: address.into(),
        auth: IdentityAuth::Spiffe {
            settings: login::SavedSpiffe {
                role: "agent".into(),
                mount: "spiffe".into(),
                audience: "vault".into(),
                trust_domain: "example.org".into(),
                spiffe_id: "spiffe://example.org/agent".into(),
                source: codetether_secrets::spiffe::SpiffeSource::svid_file(file.path().into())
                    .unwrap(),
            },
        },
    };
    crate::identity_setup::tests::check_confirmation_flow(&config).await;
    let current = || serde_json::to_value(login::load().unwrap().unwrap()).unwrap();
    assert_eq!(current(), serde_json::to_value(&old).unwrap());
    if let IdentityAuth::Spiffe { settings } = &mut config.auth {
        settings.mount = "denied".into();
    }
    crate::identity_setup::tests::check_activation(&config, false).await;
    assert_eq!(current(), serde_json::to_value(&old).unwrap());
    if let IdentityAuth::Spiffe { settings } = &mut config.auth {
        settings.mount = "spiffe".into();
    }
    crate::identity_setup::tests::check_activation(&config, true).await;
    let saved = login::load().unwrap().unwrap();
    assert_eq!(saved.address, address);
    assert!(saved.token.is_none());
    assert_eq!(
        saved.spiffe.unwrap().spiffe_id,
        "spiffe://example.org/agent"
    );
    assert_eq!(
        serde_json::to_value(saved.identity.unwrap()).unwrap(),
        serde_json::to_value(config.auth).unwrap()
    );
}
