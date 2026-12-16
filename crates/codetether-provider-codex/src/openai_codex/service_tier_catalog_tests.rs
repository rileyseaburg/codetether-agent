use super::{parse_fast_alias, supports_fast};

#[test]
fn recognizes_new_codex_fast_models() {
    assert_eq!(parse_fast_alias("gpt-5.6-sol-fast"), Some("gpt-5.6-sol"));
    assert_eq!(parse_fast_alias("gpt-6-astra-fast"), Some("gpt-6-astra"));
    assert_eq!(parse_fast_alias("gpt-reserve-fast"), Some("gpt-reserve"));
    assert!(supports_fast("openai-codex/gpt-5.6-terra"));
    assert!(supports_fast("openai-codex/codex-auto-review"));
    assert!(!supports_fast("openai-codex/gpt-5.4-mini"));
    assert!(!supports_fast("openai-codex/gpt-5.3-codex"));
}

#[test]
fn ultrafast_includes_astra_and_sol61() {
    assert_eq!(super::suffixes("gpt-6-astra"), vec!["-fast", "-ultrafast"]);
    assert_eq!(super::suffixes("gpt-6.1-sol"), vec!["-fast", "-ultrafast"]);
}

#[test]
fn gpt_6_3_astra_supports_the_fast_alias() {
    assert_eq!(parse_fast_alias("gpt-6.3-astra-fast"), Some("gpt-6.3-astra"));
    assert_eq!(super::suffixes("gpt-6.3-astra"), vec!["-fast"]);
    use codetether_provider_core::codex::{
        CodexServiceTier, ThinkingLevel, model_policy::resolve_model_and_reasoning_effort_and_service_tier,
    };
    let (model, level, tier) =
        resolve_model_and_reasoning_effort_and_service_tier("gpt-6.3-astra-fast:high", || None);
    assert_eq!(model, "gpt-6.3-astra");
    assert_eq!(level, Some(ThinkingLevel::High));
    assert_eq!(tier, Some(CodexServiceTier::Priority));
}
