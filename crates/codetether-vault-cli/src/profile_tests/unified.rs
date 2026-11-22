//! Imported SPIFFE settings enroll only at explicit login; failed login is atomic.
use codetether_secrets::{
    login::{self, IdentityAuth, IdentityConfig, SavedSpiffe},
    spiffe::SpiffeSource,
};

pub(super) async fn run(address: &str) {
    super::unified_import::run(address);
    let file = super::svid::source();
    let settings = SavedSpiffe {
        role: "agent".into(),
        mount: "spiffe".into(),
        audience: "vault".into(),
        source: SpiffeSource::SvidFile(file.path().into()),
        trust_domain: "example.org".into(),
        spiffe_id: "spiffe://example.org/agent".into(),
    };
    let config = IdentityConfig {
        address: address.into(),
        auth: IdentityAuth::Spiffe { settings },
    };
    super::unified_import::import(&serde_json::to_string(&config).unwrap(), false).unwrap();
    let pending = login::load().unwrap().unwrap();
    assert!(pending.token.is_none() && pending.spiffe.is_none());
    assert!(pending.authenticate(None, None).await.is_err());
    crate::identity_login::run(true).await.unwrap();
    let enrolled = login::load().unwrap().unwrap();
    assert!(enrolled.token.is_none() && enrolled.spiffe.is_some());
    assert_eq!(
        serde_json::to_value(crate::identity::current().unwrap()).unwrap(),
        serde_json::to_value(config).unwrap()
    );
    std::fs::write(file.path(), "invalid-svid").unwrap();
    assert!(crate::identity_login::run(true).await.is_err());
    assert_eq!(
        serde_json::to_value(login::load().unwrap()).unwrap(),
        serde_json::to_value(Some(enrolled)).unwrap()
    );
    crate::settings::logout().unwrap();
    assert!(crate::identity::current().is_err());
    assert!(crate::identity_login::run(true).await.is_err());
}
