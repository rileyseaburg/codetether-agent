//! Pure parser and wire-format validation tests (no mock servers).

use super::{
    SpiffeAuth, SpiffeSource, bundle_set::BundleSet, normalize_vault_address,
    parse_socket_endpoint, parse_spiffe_id,
};
use std::collections::HashMap;

#[test]
fn parses_spire_uri_keyed_bundle_sets_and_rejects_invalid_domains() {
    let jwks = br#"{"keys":[{"kty":"RSA","kid":"k1","n":"AQAB","e":"AQAB"}]}"#.to_vec();
    let set =
        BundleSet::from_wire(HashMap::from([("spiffe://codetether.io".into(), jwks)])).unwrap();
    assert_eq!(set.trust_domains(), ["codetether.io"]);
    assert!(
        BundleSet::from_wire(HashMap::from([(
            "spiffe://BAD/DOMAIN".into(),
            b"{}".to_vec()
        )]))
        .is_err()
    );
}

#[test]
fn validates_endpoints_roles_and_spiffe_identifiers() {
    let ok = SpiffeSource::socket("unix:///spiffe-workload-api/spire-agent.sock").unwrap();
    assert!(normalize_vault_address("http://vault.vault.svc.cluster.local:8200").is_ok());
    assert!(normalize_vault_address("http://vault.example:8200").is_err());
    assert!(
        SpiffeAuth::new(
            "https://vault.spotlessbinco.com",
            "admin",
            "spiffe",
            "vault",
            ok.clone(),
            None,
            None
        )
        .is_err()
    );
    assert!(
        SpiffeAuth::new(
            "https://vault.spotlessbinco.com",
            "codetether-agent",
            "spiffe",
            "vault",
            ok,
            Some("codetether.io"),
            None
        )
        .is_ok()
    );
    assert!(parse_socket_endpoint("unix://remote/agent.sock").is_err());
    assert!(
        parse_spiffe_id("spiffe://codetether.io/ns/a2a-system/sa/a2a-server-harvester").is_ok()
    );
}
