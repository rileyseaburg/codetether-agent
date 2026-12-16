//! One shared time budget, the next model only after a failed attempt, first decision final.
use super::attempts::{Attempt, Candidate, decide};
use anyhow::Result;
use std::time::Duration;
use tokio::time::Instant;

const BUDGET: Duration = Duration::from_secs(600);

/// Rejects models prefixed `reject:`, reports for the others, and can hang.
struct Fake {
    calls: Vec<(String, u64)>,
    hang: bool,
}

impl Attempt for Fake {
    async fn run(&mut self, candidate: &Candidate) -> Result<String> {
        self.calls
            .push((candidate.model.clone(), candidate.timeout_secs));
        if self.hang {
            // A hung verification is cut off by the agent loop at its own deadline.
            tokio::time::sleep(Duration::from_secs(candidate.timeout_secs)).await;
            anyhow::bail!("verifier stopped before a verdict: TimedOut");
        }
        if candidate.model.starts_with("reject:") {
            anyhow::bail!(
                "{}: codex-permanent: OpenAI API error (429 usage_limit_reached)",
                candidate.model
            );
        }
        Ok(format!("report by {}", candidate.model))
    }
}

fn models(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

// A paused clock keeps the whole budget available, so the carried-over seconds are exact.
#[tokio::test(start_paused = true)]
async fn next_candidate_runs_after_a_failed_attempt() {
    let mut fake = Fake {
        calls: Vec::new(),
        hang: false,
    };
    let report = decide(
        models(&["reject:openai-codex/gpt-6-astra-fast:high", "zai/glm-5.4"]),
        BUDGET,
        &mut fake,
    )
    .await
    .unwrap();
    assert_eq!(report, "report by zai/glm-5.4");
    assert_eq!(
        fake.calls,
        [
            ("reject:openai-codex/gpt-6-astra-fast:high".to_string(), 600),
            ("zai/glm-5.4".to_string(), 600)
        ],
        "an unused budget carries over to the next model"
    );
}

#[tokio::test(start_paused = true)]
async fn first_decision_is_final() {
    let mut fake = Fake {
        calls: Vec::new(),
        hang: false,
    };
    let report = decide(models(&["a/m1", "b/m2"]), BUDGET, &mut fake)
        .await
        .unwrap();
    assert_eq!(report, "report by a/m1");
    assert_eq!(
        fake.calls,
        [("a/m1".to_string(), 600)],
        "a reached decision must not be shopped"
    );
}

#[tokio::test]
async fn every_failure_is_reported_with_its_model() {
    let mut fake = Fake {
        calls: Vec::new(),
        hang: false,
    };
    let error = decide(models(&["reject:a/m1", "reject:b/m2"]), BUDGET, &mut fake)
        .await
        .unwrap_err();
    let text = error.to_string();
    for expected in ["a/m1", "b/m2", "429"] {
        assert!(text.contains(expected), "{text}");
    }
}

#[tokio::test]
async fn single_failure_is_returned_unchanged() {
    let mut fake = Fake {
        calls: Vec::new(),
        hang: false,
    };
    let error = decide(models(&["reject:a/m1"]), BUDGET, &mut fake)
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "reject:a/m1: codex-permanent: OpenAI API error (429 usage_limit_reached)"
    );
}

#[tokio::test(start_paused = true)]
async fn time_budget_is_shared_not_multiplied() {
    let started = Instant::now();
    let mut fake = Fake {
        calls: Vec::new(),
        hang: true,
    };
    let error = decide(models(&["a/m1", "b/m2"]), BUDGET, &mut fake)
        .await
        .unwrap_err();
    assert!(
        started.elapsed() <= Duration::from_secs(601),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(
        fake.calls,
        [("a/m1".to_string(), 600)],
        "a hung model consumes the budget instead of multiplying it"
    );
    let text = error.to_string();
    assert!(text.contains("b/m2") && text.contains("budget"), "{text}");
}
