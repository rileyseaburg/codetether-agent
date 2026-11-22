//! Notice selection tests never authenticate or expose saved credential contents.
use super::*;

#[test]
fn identity_onboarding_missing_and_token_profiles_offer_setup() {
    let text = for_profile(None).unwrap();
    assert!(text.contains("identity setup"));
    assert!(text.contains("SPIFFE is optional"));
    assert!(text.contains("your administrator"));
    let mut profile = Profile::without_token("https://vault.example".into());
    profile.token = Some("fixture-sensitive-token".into());
    assert_eq!(for_profile(Some(&profile)), Some(text));
    assert!(!text.contains("fixture-sensitive-token"));
}

#[test]
fn identity_onboarding_respects_explicit_authentication_choices() {
    for method in ["spiffe", "approle", "oidc", "unknown"] {
        assert!(explicit_workload(Some(method), None));
    }
    assert!(explicit_workload(None, Some("worker")));
    assert!(!explicit_workload(Some("token"), Some(" ")));
    let mut profile = Profile::without_token("https://vault.example".into());
    profile.identity = Some(IdentityAuth::Oidc {
        mount: "oidc".into(),
        role: "agent".into(),
    });
    assert!(for_profile(Some(&profile)).is_none());
    profile.identity = Some(IdentityAuth::Device {
        issuer: "https://id.example".into(),
        client_id: "cli".into(),
        mount: "jwt".into(),
        role: "agent".into(),
    });
    assert!(for_profile(Some(&profile)).is_none());
}

#[test]
fn identity_onboarding_distinguishes_imported_and_enrolled_spiffe() {
    let settings = super::super::SavedSpiffe {
        role: "agent".into(),
        mount: "spiffe".into(),
        audience: "vault".into(),
        source: crate::spiffe::SpiffeSource::Socket(std::env::temp_dir().join("agent.sock")),
        trust_domain: "example.org".into(),
        spiffe_id: "spiffe://example.org/agent".into(),
    };
    let mut profile = Profile::without_token("https://vault.example".into());
    profile.identity = Some(IdentityAuth::Spiffe {
        settings: settings.clone(),
    });
    let text = for_profile(Some(&profile)).unwrap();
    assert!(text.contains("codetether vault login"));
    assert!(!text.contains("identity init --method"));
    profile.spiffe = Some(settings);
    assert!(for_profile(Some(&profile)).is_none());
}
