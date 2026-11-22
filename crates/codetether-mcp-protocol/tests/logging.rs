use codetether_mcp_protocol::{LogLevel, LoggingMessageParams};
use serde_json::{from_value, json, to_value};

#[test]
fn logging_levels_keep_lowercase_spelling_and_copy() {
    let levels = [
        LogLevel::Debug,
        LogLevel::Info,
        LogLevel::Notice,
        LogLevel::Warning,
        LogLevel::Error,
        LogLevel::Critical,
        LogLevel::Alert,
        LogLevel::Emergency,
    ];
    let names = [
        "debug",
        "info",
        "notice",
        "warning",
        "error",
        "critical",
        "alert",
        "emergency",
    ];
    for (level, name) in levels.into_iter().zip(names) {
        let copy = level;
        assert_eq!(to_value(level).unwrap(), json!(name));
        assert_eq!(to_value(copy).unwrap(), json!(name));
        assert!(from_value::<LogLevel>(json!(name)).is_ok());
    }
    assert!(from_value::<LogLevel>(json!("INFO")).is_err());
}

#[test]
fn logging_payload_is_required_but_logger_is_optional() {
    let wire = json!({"level":"info","data":{"message":"hello"}});
    let entry: LoggingMessageParams = from_value(wire.clone()).unwrap();
    assert!(entry.logger.is_none());
    assert_eq!(to_value(entry).unwrap(), wire);
    let entry: LoggingMessageParams =
        from_value(json!({"level":"error","logger":"test","data":null})).unwrap();
    assert_eq!(entry.logger.as_deref(), Some("test"));
    assert!(from_value::<LoggingMessageParams>(json!({"level":"info"})).is_err());
}
