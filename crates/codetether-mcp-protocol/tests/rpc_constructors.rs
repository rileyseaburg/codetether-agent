use codetether_mcp_protocol::*;
use serde_json::{json, to_value};

#[test]
fn constructors_keep_version_ids_and_optional_payloads() {
    let request = JsonRpcRequest::new(7, "tools/list", None);
    assert_eq!(
        to_value(request).unwrap(),
        json!({"jsonrpc":"2.0", "id":7, "method":"tools/list"})
    );
    let request = JsonRpcRequest::new("named".to_owned(), "ping", Some(json!(null)));
    assert_eq!(
        to_value(request).unwrap(),
        json!({"jsonrpc":"2.0", "id":"named", "method":"ping", "params":null})
    );
    let notification = JsonRpcNotification::new("ready", None);
    assert_eq!(
        to_value(notification).unwrap(),
        json!({"jsonrpc":"2.0", "method":"ready"})
    );
    let response = JsonRpcResponse::success(RequestId::Number(7), json!(null));
    assert!(response.result.is_some());
    assert!(response.error.is_none());
    assert_eq!(
        to_value(response).unwrap(),
        json!({"jsonrpc":"2.0", "id":7, "result":null})
    );
    assert_eq!(PROTOCOL_VERSION, "2024-11-05");
    assert_eq!(JSONRPC_VERSION, "2.0");
}

#[test]
fn error_helpers_preserve_codes_and_messages() {
    let errors = [
        (JsonRpcError::parse_error("parse"), -32700, "parse"),
        (JsonRpcError::invalid_request("request"), -32600, "request"),
        (
            JsonRpcError::method_not_found("method"),
            -32601,
            "Method not found: method",
        ),
        (JsonRpcError::invalid_params("params"), -32602, "params"),
        (JsonRpcError::internal_error("internal"), -32603, "internal"),
    ];
    for (error, code, message) in errors {
        assert_eq!(error.code, code);
        assert_eq!(error.message, message);
        assert!(error.data.is_none());
        let response = JsonRpcResponse::error(RequestId::String("id".into()), error);
        assert!(response.result.is_none());
        assert_eq!(
            to_value(response).unwrap(),
            json!({"jsonrpc":"2.0", "id":"id", "error":{"code":code, "message":message}})
        );
    }
}
