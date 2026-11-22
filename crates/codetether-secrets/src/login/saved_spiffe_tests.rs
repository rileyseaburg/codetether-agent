//! Saved workload profiles retain pins but do not need a cached token.
use super::*;
use crate::spiffe::SpiffeSource;

fn profile() -> Profile {
    let mut profile = Profile::without_token("https://vault.example".into());
    profile.spiffe = Some(SavedSpiffe {
        role: "agent".into(),
        mount: "spiffe".into(),
        audience: "vault".into(),
        source: SpiffeSource::Socket(std::env::temp_dir().join("agent.sock")),
        trust_domain: "example.org".into(),
        spiffe_id: "spiffe://example.org/agent".into(),
    });
    profile
}

#[test]
fn native_spiffe_profile_roundtrip_and_legacy_token_compatibility() {
    let _lock = test_env::lock();
    let dir = tempfile::tempdir().unwrap();
    let _env = test_env::Directory::set(dir.path());
    let legacy: Profile =
        serde_json::from_str(r#"{"address":"https://vault.example","token":"old"}"#).unwrap();
    assert!(legacy.spiffe.is_none());
    save(&profile()).unwrap();
    let loaded = load().unwrap().unwrap();
    assert!(loaded.token.is_none());
    assert_eq!(
        loaded.spiffe.as_ref().unwrap().spiffe_id,
        "spiffe://example.org/agent"
    );
    assert!(loaded.spiffe.unwrap().auth(&loaded.address).is_ok());
}

#[test]
fn native_spiffe_invalid_settings_never_replace_profile() {
    let _lock = test_env::lock();
    let dir = tempfile::tempdir().unwrap();
    let _env = test_env::Directory::set(dir.path());
    save(&profile()).unwrap();
    for bad in ["root", "admin"] {
        let mut candidate = profile();
        candidate.spiffe.as_mut().unwrap().role = bad.into();
        assert!(save(&candidate).is_err());
    }
    let mut candidate = profile();
    candidate.spiffe.as_mut().unwrap().trust_domain = "other.org".into();
    assert!(save(&candidate).is_err());
    assert_eq!(load().unwrap().unwrap().spiffe.unwrap().role, "agent");
    assert!(Profile::without_token(candidate.address).spiffe.is_none());
}
