//! Ordered verifier attempts: an explicit selection stands alone, implicit ones fall back.
use crate::{select_verifier_model, verifier_model_attempts};

const QUOTA_EXHAUSTED: &str = "openai-codex/gpt-6-astra-fast:high";
const WORKER: &str = "zai/glm-5.4";

#[test]
fn implicit_candidates_put_the_independent_default_before_the_worker() {
    assert_eq!(
        verifier_model_attempts(None, Some(WORKER), Some(QUOTA_EXHAUSTED)),
        [QUOTA_EXHAUSTED, WORKER]
    );
}

#[test]
fn explicit_selection_is_never_substituted() {
    assert_eq!(
        verifier_model_attempts(Some(WORKER), Some("a/m1"), Some("b/m2")),
        [WORKER]
    );
}

#[test]
fn blank_override_falls_back_to_implicit_order() {
    assert_eq!(
        verifier_model_attempts(Some("  "), Some(WORKER), Some(QUOTA_EXHAUSTED)),
        [QUOTA_EXHAUSTED, WORKER]
    );
}

#[test]
fn candidates_are_trimmed_non_empty_and_deduplicated() {
    assert_eq!(
        verifier_model_attempts(None, Some(" a/m1 "), Some("a/m1")),
        ["a/m1"]
    );
    assert!(verifier_model_attempts(None, Some("  "), None).is_empty());
}

#[test]
fn first_candidate_matches_select_verifier_model() {
    for explicit in [None, Some("x/m9"), Some("  ")] {
        for worker in [None, Some(WORKER)] {
            for default in [None, Some(QUOTA_EXHAUSTED), Some(WORKER)] {
                assert_eq!(
                    verifier_model_attempts(explicit, worker, default)
                        .first()
                        .cloned(),
                    select_verifier_model(explicit, worker, default),
                    "explicit={explicit:?} worker={worker:?} default={default:?}"
                );
            }
        }
    }
}
