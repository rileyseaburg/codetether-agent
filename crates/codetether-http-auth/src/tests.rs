use super::{AuthState, util::constant_time_eq};
use std::sync::{Mutex, OnceLock};

static AUTH_ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

#[test]
fn constant_time_eq_works() {
    assert!(constant_time_eq(b"hello", b"hello"));
    assert!(!constant_time_eq(b"hello", b"world"));
    assert!(!constant_time_eq(b"short", b"longer"));
}

#[test]
fn auth_state_generates_token_when_env_missing() {
    let lock = AUTH_ENV_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock.lock().expect("auth env lock");
    let previous = std::env::var_os("CODETETHER_AUTH_TOKEN");
    unsafe {
        std::env::remove_var("CODETETHER_AUTH_TOKEN");
    }
    let state = AuthState::from_env();
    match previous {
        Some(value) => unsafe {
            std::env::set_var("CODETETHER_AUTH_TOKEN", value);
        },
        None => unsafe {
            std::env::remove_var("CODETETHER_AUTH_TOKEN");
        },
    }
    assert_eq!(state.token().len(), 64);
}

#[test]
fn public_paths_include_ios_universal_link_endpoints() {
    let state = AuthState::with_token("test-token");
    assert!(state.is_public_path("/health"));
    assert!(state.is_public_path("/.well-known/apple-app-site-association"));
    assert!(state.is_public_path("/ios/auth/callback"));
    assert!(!state.is_public_path("/api/version"));
}

#[test]
fn replay_cache_rejects_duplicate_jti() {
    use super::oidc::ReplayCache;
    use std::time::Duration;

    let cache = ReplayCache::new(Duration::from_secs(60));
    assert!(cache.check_and_record("thumb-1", "jti-abc"));
    assert!(!cache.check_and_record("thumb-1", "jti-abc"));
    assert!(cache.check_and_record("thumb-1", "jti-def"));
    assert!(cache.check_and_record("thumb-2", "jti-abc"));
}

#[test]
fn access_token_hash_is_rfc9449_sha256_base64url() {
    use super::oidc::access_token_hash;
    // RFC 9449 Section 4.2 / standard SHA-256 base64url no-pad (43 chars for 32 bytes)
    let ath = access_token_hash("example-access-token");
    assert_eq!(ath.len(), 43);
    assert!(!ath.contains('='));
    assert!(!ath.contains('+'));
    assert!(!ath.contains('/'));
}
