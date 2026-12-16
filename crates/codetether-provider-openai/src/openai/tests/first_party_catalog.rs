//! The curated first-party OpenAI catalog leads with GPT-6.3 Astra.

#[test]
fn openai_default_catalog_leads_with_gpt_6_3_astra() {
    let models = super::super::openai_models::openai_default_models();
    let ids: Vec<&str> = models.iter().map(|model| model.id.as_str()).collect();
    assert_eq!(ids, ["gpt-6.3-astra", "gpt-4o", "gpt-4o-mini", "o1"]);
    let astra = &models[0];
    assert_eq!(astra.name, "GPT-6.3 Astra");
    assert_eq!(astra.provider, "openai");
    assert_eq!(astra.context_window, 272_000);
    assert_eq!(astra.max_output_tokens, Some(128_000));
    assert!(astra.supports_vision);
    assert!(astra.supports_tools);
    assert!(astra.supports_streaming);
    assert_eq!(astra.input_cost_per_million, None);
    assert_eq!(astra.output_cost_per_million, None);
    let gpt_4o = &models[1];
    assert_eq!(
        (gpt_4o.context_window, gpt_4o.max_output_tokens),
        (128_000, Some(16_384))
    );
    assert_eq!(
        (
            gpt_4o.input_cost_per_million,
            gpt_4o.output_cost_per_million
        ),
        (Some(2.5), Some(10.0))
    );
}
