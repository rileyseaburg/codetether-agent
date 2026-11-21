//! Parse `GEMINI_CLI_CUSTOM_HEADERS` comma-separated `Key: Value` pairs.

/// Parse comma-separated `Header: Value` pairs matching `gemini-cli`.
///
/// # Examples
/// ```rust
/// use codetether_provider_gemini_cli::headers::parse_custom_headers;
///
/// let parsed = parse_custom_headers("X-Foo: bar, X-Baz: qux");
/// assert_eq!(parsed, vec![("X-Foo".into(), "bar".into()), ("X-Baz".into(), "qux".into())]);
/// ```
pub fn parse_custom_headers(raw: &str) -> Vec<(String, String)> {
    raw.split(',')
        .filter_map(|entry| {
            let (name, value) = entry.split_once(':')?;
            let name = name.trim();
            let value = value.trim();
            if name.is_empty() || value.is_empty() {
                return None;
            }
            Some((name.to_string(), value.to_string()))
        })
        .collect()
}
