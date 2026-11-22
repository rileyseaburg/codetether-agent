//! Environment overrides remain authoritative over persisted workload profiles.
use super::selection::bypass_values;

#[test]
fn native_spiffe_profile_preserves_explicit_environment_precedence() {
    assert!(!bypass_values(None, None, None));
    assert!(!bypass_values(Some("saved"), Some(" "), None));
    assert!(bypass_values(Some("env"), None, None));
    assert!(bypass_values(None, Some("worker"), None));
    assert!(bypass_values(None, None, Some("spiffe")));
    assert!(bypass_values(None, None, Some("approle")));
}
