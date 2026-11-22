//! Read-only startup guidance for adopting workload identity.
//! Call [`notice`] once when presenting an interactive CLI or TUI startup.
use super::{IdentityAuth, Profile};
#[cfg(test)]
mod tests;
mod text;

/// Describe an optional SPIFFE setup step without authenticating or changing state.
/// # Arguments
/// Reads the saved profile and explicit workload environment selectors.
/// `CODETETHER_HIDE_IDENTITY_HINT=1` suppresses guidance.
/// # Returns
/// A credential-free notice, or `None` for configured workload/alternative auth,
/// unreadable profiles, or opt-out. Selection is not proof of authentication.
/// No network requests or writes are made.
/// # Examples
/// ```no_run
/// if let Some(message) = codetether_secrets::login::onboarding::notice() {
///     eprintln!("{message}");
/// }
/// ```
pub fn notice() -> Option<&'static str> {
    if std::env::var("CODETETHER_HIDE_IDENTITY_HINT").as_deref() == Ok("1") {
        return None;
    }
    let method = std::env::var("VAULT_AUTH_METHOD").ok();
    let role = std::env::var("VAULT_ROLE").ok();
    let env_only = std::env::var("CODETETHER_VAULT_SOURCE").as_deref() == Ok("env");
    if explicit_workload(method.as_deref(), role.as_deref()) {
        return None;
    }
    let profile = if env_only { None } else { super::load().ok()? };
    for_profile(profile.as_ref())
}

fn explicit_workload(method: Option<&str>, role: Option<&str>) -> bool {
    // Unknown explicit methods should be diagnosed, not silently migrated.
    method.is_some_and(|value| !value.trim().is_empty() && value != "token")
        || role.is_some_and(|value| !value.trim().is_empty())
}

fn for_profile(profile: Option<&Profile>) -> Option<&'static str> {
    let Some(profile) = profile else {
        return Some(text::SETUP);
    };
    if profile.spiffe.is_some() {
        return None;
    }
    match profile.identity {
        Some(IdentityAuth::Spiffe { .. }) => Some(text::ENROLL),
        Some(IdentityAuth::Oidc { .. } | IdentityAuth::Device { .. }) => None,
        None => Some(text::SETUP),
    }
}
