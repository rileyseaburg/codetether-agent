use super::*;
impl RetryHost {
    pub fn new() -> Self {
        Self {
            attempt: Attempt {
                derived: DerivedContext {
                    messages: vec![],
                    origin_len: 0,
                    compressed: false,
                    dropped_ranges: vec![],
                    provenance: vec![],
                    resolutions: vec![],
                },
                proactive: None,
                bucket: codetether_context_policy::relevance::bucket_for_messages(&[]),
                policy: DerivePolicy::default(),
                count: 1,
                upstream_retries: 0,
            },
            failures: 0,
        }
    }
}
