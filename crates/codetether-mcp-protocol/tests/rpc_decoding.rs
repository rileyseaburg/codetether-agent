use codetether_mcp_protocol::*;
use serde_json::{from_value, json, to_value};

#[test]
fn response_decoding_remains_permissive_not_validated() {
    let response: JsonRpcResponse = from_value(json!({"jsonrpc":"custom", "id":1})).unwrap();
    assert_eq!(response.jsonrpc, "custom");
    assert!(response.result.is_none());
    assert!(response.error.is_none());
    let response: JsonRpcResponse = from_value(json!({
        "jsonrpc":"2.0", "id":1, "result":2,
        "error":{"code":-1, "message":"both", "data":{"x":true}}
    }))
    .unwrap();
    assert_eq!(response.result, Some(json!(2)));
    assert_eq!(response.error.unwrap().data, Some(json!({"x":true})));
}

#[test]
fn null_optionals_decode_to_none_and_unknown_fields_are_ignored() {
    let response: JsonRpcResponse =
        from_value(json!({"jsonrpc":"2.0", "id":1, "result":null, "error":null, "extra":true}))
            .unwrap();
    assert_eq!(
        to_value(response).unwrap(),
        json!({"jsonrpc":"2.0", "id":1})
    );
    let request: JsonRpcRequest =
        from_value(json!({"jsonrpc":"custom", "id":"", "method":"", "params":null})).unwrap();
    assert!(request.params.is_none());
    assert_eq!(request.jsonrpc, "custom");
    let notification: JsonRpcNotification =
        from_value(json!({"jsonrpc":"2.0", "method":"ping"})).unwrap();
    assert!(notification.params.is_none());
}

#[test]
fn required_envelope_fields_and_integer_error_codes_stay_required() {
    assert!(from_value::<JsonRpcRequest>(json!({"id":1, "method":"ping"})).is_err());
    assert!(from_value::<JsonRpcNotification>(json!({"jsonrpc":"2.0"})).is_err());
    assert!(from_value::<JsonRpcError>(json!({"code":2147483648_i64, "message":"bad"})).is_err());
    let error: JsonRpcError = from_value(json!({"code":1, "message":"", "data":null})).unwrap();
    assert_eq!(to_value(error).unwrap(), json!({"code":1, "message":""}));
}
