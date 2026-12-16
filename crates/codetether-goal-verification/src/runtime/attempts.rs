//! One shared time budget across ordered verifier models; the first decision is final.

use std::time::Duration;
use tokio::time::Instant;

/// A verifier model to run next and the seconds it may still use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Candidate {
    pub(super) model: String,
    pub(super) timeout_secs: u64,
}

/// One verifier execution for a candidate model.
pub(super) trait Attempt {
    /// Run the candidate and return its report.
    ///
    /// # Errors
    ///
    /// Returns an error when the model fails before producing any report.
    async fn run(&mut self, candidate: &Candidate) -> anyhow::Result<String>;
}

/// Try each model in order until one reaches a decision.
///
/// A model that fails before any report hands its unused time to the next one,
/// so a rejected first choice (for example an exhausted provider quota) no
/// longer fails the whole verification while the total budget stays unchanged.
/// The first report decides, whether it passes or fails the claim: later models
/// are never consulted for a different answer.
///
/// # Arguments
///
/// * `models` — Ordered candidates; the first is the normal selection.
/// * `budget` — Total wall-clock time available to every attempt.
/// * `attempt` — Runs one candidate.
///
/// # Errors
///
/// With a single model its original error is returned unchanged; otherwise an
/// error naming every model tried with its failure.
///
/// # Examples
///
/// ```text
/// let report = decide(models, Duration::from_secs(600), &mut bound).await?;
/// ```
pub(super) async fn decide<A: Attempt>(
    models: Vec<String>,
    budget: Duration,
    attempt: &mut A,
) -> anyhow::Result<String> {
    let mut attempts = Attempts::new(models, budget);
    while let Some(candidate) = attempts.next() {
        match attempt.run(&candidate).await {
            Ok(report) => return Ok(report),
            Err(error) => attempts.failed(error),
        }
    }
    Err(attempts.exhausted())
}

/// Ordered attempts of one verification, sharing a single time budget.
#[derive(Debug)]
struct Attempts {
    pending: Vec<String>,
    deadline: Instant,
    current: Option<String>,
    /// Each model with its failure text; `None` means no time was left to run it.
    records: Vec<(String, Option<String>)>,
    /// Original error while one attempt is the only record.
    sole: Option<anyhow::Error>,
}

impl Attempts {
    fn new(mut models: Vec<String>, budget: Duration) -> Self {
        models.reverse();
        Self {
            pending: models,
            deadline: Instant::now() + budget,
            current: None,
            records: Vec::new(),
            sole: None,
        }
    }

    /// The next model to run and the time it may use, or `None` once nothing can.
    fn next(&mut self) -> Option<Candidate> {
        loop {
            let model = self.pending.pop()?;
            let left = self.deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                self.records.push((model, None));
                self.sole = None;
                continue;
            }
            self.current = Some(model.clone());
            return Some(Candidate {
                model,
                timeout_secs: left.as_secs().max(1),
            });
        }
    }

    /// Record that the current model failed before reaching a verdict.
    fn failed(&mut self, error: anyhow::Error) {
        let Some(model) = self.current.take() else {
            return;
        };
        tracing::warn!(model = %model, error = %error, "Verifier model failed before reaching a verdict");
        self.records.push((model, Some(format!("{error:#}"))));
        self.sole = (self.records.len() == 1).then_some(error);
    }

    /// The error to return once no model reached a decision.
    fn exhausted(self) -> anyhow::Error {
        if let Some(error) = self.sole {
            return error;
        }
        let failures: Vec<String> = self
            .records
            .iter()
            .map(|(model, failure)| {
                failure.as_deref().map_or_else(
                    || format!("{model}: verification time budget exhausted"),
                    |failure| format!("{model}: {failure}"),
                )
            })
            .collect();
        anyhow::anyhow!(
            "no verifier model reached a decision ({} tried): {}",
            self.records.len(),
            failures.join(" | ")
        )
    }
}
