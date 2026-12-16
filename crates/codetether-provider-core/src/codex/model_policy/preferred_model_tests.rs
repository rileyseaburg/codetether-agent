//! Preference order against offline and live-shaped catalogs.

use super::{preferred_from, preferred_model};
use crate::codex::model_catalog;

#[test]
fn offline_seed_prefers_gpt_6_3_astra() {
    assert_eq!(preferred_model(), Some("gpt-6.3-astra"));
    assert_eq!(
        preferred_from(model_catalog::chatgpt_models()),
        Some("gpt-6.3-astra")
    );
}

#[test]
fn live_shaped_catalogs_decide_the_preference() {
    let listed = ["gpt-6-astra", "gpt-6.3-astra", "gpt-5.5"];
    assert_eq!(preferred_from(&listed), Some("gpt-6.3-astra"));
    let gated = ["gpt-6-astra", "gpt-5.5"];
    assert_eq!(preferred_from(&gated), None);
    assert_eq!(preferred_from(&[]), None);
}
