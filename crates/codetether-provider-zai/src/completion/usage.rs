//! Application token accounting uses the same cache adjustment as streaming.
use crate::{Usage, response_wire::ZaiResponse};
pub(super) fn usage(response: &ZaiResponse) -> Usage {
    response
        .usage
        .as_ref()
        .map(crate::usage::convert)
        .unwrap_or_default()
}
