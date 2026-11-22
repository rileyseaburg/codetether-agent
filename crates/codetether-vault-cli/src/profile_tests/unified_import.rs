//! Invalid imports retain credentials; explicit valid imports always clear them.
use codetether_secrets::login::{self, IdentityAuth};

pub(super) fn import(text: &str, toml: bool) -> anyhow::Result<()> {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(if toml { "id.toml" } else { "id.json" });
    std::fs::write(&file, text).unwrap();
    crate::identity::execute(crate::identity::Action::Set { file })
}

pub(super) fn run(address: &str) {
    let mut saved = login::Profile::without_token(address.into());
    saved.token = Some("fixture-token".into());
    login::save(&saved).unwrap();
    for bad in [
        "{}".to_owned(),
        "x".repeat(65537),
        format!(
            r#"{{"address":"{address}","token":"secret","auth":{{"method":"oidc","mount":"oidc","role":"agent"}}}}"#
        ),
    ] {
        assert!(import(&bad, false).is_err());
        assert_eq!(login::load().unwrap().unwrap().token, saved.token);
    }
    for method in ["oidc", "device"] {
        let mut text = format!(
            "address = '{address}'\n[auth]\nmethod = '{method}'\nmount = 'customer'\nrole = 'agent'\n"
        );
        if method == "device" {
            text.push_str("issuer = 'https://login.customer.example/realms/customer'\nclient_id = 'customer-cli'\n");
        }
        login::save(&saved).unwrap();
        import(&text, true).unwrap();
        let profile = login::load().unwrap().unwrap();
        assert!(profile.token.is_none() && profile.spiffe.is_none());
        let public = crate::identity::current().unwrap();
        assert_eq!(public.address, address);
        assert!(matches!(
            public.auth,
            IdentityAuth::Oidc { .. } | IdentityAuth::Device { .. }
        ));
        let export = serde_json::to_string(&public).unwrap();
        assert!(!export.contains("token"));
        import(&export, false).unwrap();
        crate::identity::execute(crate::identity::Action::Show).unwrap();
    }
    crate::settings::url("https://different.example").unwrap();
    assert!(login::load().unwrap().unwrap().identity.is_none());
}
