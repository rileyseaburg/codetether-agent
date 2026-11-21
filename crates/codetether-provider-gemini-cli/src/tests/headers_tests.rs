//! Tests for Antigravity / Gemini CLI User-Agent and custom headers.
use crate::headers::{build_headers, format_user_agent, parse_custom_headers};

#[test]
fn formats_antigravity_user_agent() {
    let ua = format_user_agent("1.5.14");
    assert!(ua.starts_with("antigravity/cli/1.5.14 (aidev_client;"));
    assert!(ua.contains("auth_method=consumer)"));
}

#[test]
fn builds_bearer_and_json_headers() {
    let hdrs = build_headers("ya29.abc", "gemini-3.8-flash-medium").unwrap();
    assert_eq!(hdrs["authorization"], "Bearer ya29.abc");
    assert_eq!(hdrs["content-type"], "application/json");
    let ua = hdrs["user-agent"].to_str().unwrap();
    assert!(ua.starts_with("antigravity/cli/"));
}

#[test]
fn parses_custom_headers_csv() {
    let parsed = parse_custom_headers("X-Test-A: 1, X-Test-B: two:three, invalid");
    assert_eq!(
        parsed,
        vec![
            ("X-Test-A".to_string(), "1".to_string()),
            ("X-Test-B".to_string(), "two:three".to_string()),
        ]
    );
}
