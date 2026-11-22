use codetether_mcp_protocol::RequestId;
use serde_json::{from_value, json, to_value};
use std::collections::HashSet;

#[test]
fn request_ids_keep_exact_types_and_conversion_traits() {
    let numeric = RequestId::from(-42_i64);
    let textual = RequestId::from("-42".to_owned());
    assert_ne!(numeric, textual);
    assert_eq!(to_value(&numeric).unwrap(), json!(-42));
    assert_eq!(to_value(&textual).unwrap(), json!("-42"));
    let values = HashSet::from([numeric.clone(), textual.clone()]);
    assert!(values.contains(&numeric));
    assert!(values.contains(&textual));
    for id in [
        numeric,
        textual,
        RequestId::Number(i64::MIN),
        RequestId::Number(i64::MAX),
    ] {
        assert_eq!(from_value::<RequestId>(to_value(&id).unwrap()).unwrap(), id);
    }
}

#[test]
fn request_ids_reject_non_integral_or_out_of_range_values() {
    for invalid in [
        json!(null),
        json!(true),
        json!(1.5),
        json!([]),
        json!({}),
        json!(u64::MAX),
    ] {
        assert!(from_value::<RequestId>(invalid).is_err());
    }
    assert_eq!(
        from_value::<RequestId>(json!("")).unwrap(),
        RequestId::String(String::new())
    );
}
