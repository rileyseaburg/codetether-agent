//! GPT-6.3 Astra reasoning levels from the offline bundled catalog.

use super::{supported_levels, supports};

const EXPECTED: [&str; 6] = ["low", "medium", "high", "xhigh", "max", "ultra"];

#[test]
fn gpt_6_3_astra_supports_low_through_ultra_but_not_persistent() {
    assert_eq!(supported_levels("gpt-6.3-astra"), EXPECTED);
    assert_eq!(
        supported_levels("openai-codex/gpt-6.3-astra-fast"),
        EXPECTED
    );
    assert!(!supports("gpt-6.3-astra", "persistent"));
    assert!(!supports("gpt-6.3-astra", "none"));
}

#[test]
fn ultra_effort_survives_alias_resolution_for_gpt_6_3_astra() {
    use crate::codex::{
        ThinkingLevel, model_policy::resolve_model_and_reasoning_effort_and_service_tier,
    };
    let (model, level, tier) =
        resolve_model_and_reasoning_effort_and_service_tier("gpt-6.3-astra:ultra", || None);
    assert_eq!(model, "gpt-6.3-astra");
    assert_eq!(level, Some(ThinkingLevel::Ultra));
    assert_eq!(tier, None);
}
