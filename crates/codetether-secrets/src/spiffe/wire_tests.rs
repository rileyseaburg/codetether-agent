//! Pin the package-less SPIFFE Workload API methods and request wire fields.

use super::{proto::*, workload_channel::workload_request};
use prost::Message;

#[test]
fn workload_api_has_no_protobuf_package_prefix() {
    assert_eq!(FETCH_JWT_SVID, "/SpiffeWorkloadAPI/FetchJWTSVID");
    assert_eq!(FETCH_JWT_BUNDLES, "/SpiffeWorkloadAPI/FetchJWTBundles");
}

#[test]
fn jwt_request_pins_wire_fields_and_workload_header() {
    let request = workload_request(JwtSvidRequest {
        audience: vec!["vault".into()],
        spiffe_id: "spiffe://example.org/agent".into(),
    });
    assert_eq!(
        request.metadata().get("workload.spiffe.io").unwrap(),
        "true"
    );
    let mut expected = b"\x0a\x05vault\x12\x1a".to_vec();
    expected.extend_from_slice(b"spiffe://example.org/agent");
    // The SPIFFE ID is 26 bytes, encoded as field two, not field one.
    assert_eq!(request.get_ref().encode_to_vec(), expected);
}

#[test]
fn jwt_bundle_map_uses_field_one() {
    let mut entry = b"\x0a\x0bexample.org\x12\x02{}".to_vec();
    let mut wire = vec![0x0a, entry.len() as u8];
    wire.append(&mut entry);
    let response = JwtBundlesResponse::decode(wire.as_slice()).unwrap();
    assert_eq!(response.bundles["example.org"], b"{}");
    assert!(JwtBundlesRequest {}.encode_to_vec().is_empty());
}
