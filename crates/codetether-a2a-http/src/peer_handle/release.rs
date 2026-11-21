//! Process-global discovery state released when an endpoint stops.
use codetether_a2a_discovery::{local_identity, routes};

/// Clear the identity for `name` and the routes learned while it was active.
///
/// Routes are only cleared when `name` is still the active identity, so a
/// newer endpoint in the same process keeps the peers it has learned.
///
/// # Arguments
///
/// * `name` - Advertised name of the endpoint that is stopping.
///
/// # Returns
///
/// Unit after the identity and its learned routes are cleared.
///
/// # Examples
///
/// ```rust
/// codetether_a2a_http::peer_handle::release("not-the-active-endpoint");
/// ```
pub fn release(name: &str) {
    if local_identity::current_name().as_deref() == Some(name) {
        routes::clear();
    }
    local_identity::deactivate(name);
}
