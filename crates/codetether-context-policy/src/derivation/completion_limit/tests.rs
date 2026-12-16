use super::*;

#[test]
fn glm_recovers_from_small_inherited_limits_and_bounds_growth() {
    for session in [2_000, 8_192, 16_384] {
        assert_eq!(
            [0, 1, 2, 255].map(|n| target::glm_limit(session, None, n)),
            [16_384, 32_768, 65_536, 65_536]
        );
    }
    assert_eq!(target::glm_limit(64_000, None, 1), 65_536);
    assert_eq!(target::glm_limit(96_000, None, 2), 96_000);
    assert_eq!(target::glm_limit(16_384, Some(2_000), 2), 2_000);
}

#[test]
fn bare_and_qualified_glm_share_the_same_reservation() {
    let initial = for_target("zai", "glm-5.4", 0);
    for model in ["glm-5.4", "zai/glm-5.4", "zhipuai/GLM-5.4"] {
        assert_eq!(session_completion_max_tokens_for_model(model), initial);
        assert_eq!(
            super::super::input_budget::usable(model),
            super::super::input_budget::for_completion(model, initial)
        );
    }
}

#[test]
fn other_models_never_inherit_glm_retries() {
    let session = session_completion_max_tokens();
    for (provider, model) in [
        ("zai", "glm-5.40"),
        ("other", "glm-5.4"),
        ("zai", "glm-5.3"),
    ] {
        let window = codetether_provider_core::limits::context_window_for_model(model);
        assert_eq!(
            for_target(provider, model, 2),
            cap_for_window(session, window)
        );
    }
}
