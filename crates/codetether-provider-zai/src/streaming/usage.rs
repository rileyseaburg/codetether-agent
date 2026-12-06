//! Application SSE usage conversion without double-counting cached input.
use crate::{Usage, ZaiUsage};
pub(super) fn total_prompt(usage: &ZaiUsage) -> Usage {
    crate::usage::convert(usage)
}
