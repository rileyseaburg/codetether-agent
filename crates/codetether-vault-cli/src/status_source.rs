//! Classify explicit workload overrides before reading a saved profile.
pub(crate) fn workload_source(method: Option<&str>, role: Option<&str>) -> Option<&'static str> {
    match method.map(str::trim) {
        Some("spiffe") => Some("spiffe"),
        Some("approle") => Some("approle"),
        _ if role.is_some_and(|val| !val.trim().is_empty()) => Some("kubernetes"),
        _ => None,
    }
}
