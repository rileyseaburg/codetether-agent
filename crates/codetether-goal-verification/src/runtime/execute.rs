//! Resolve provider identity before executing a bounded verification run.
use super::{Host, Run, attempts::Attempt};
use crate::VerificationRequest;
use codetether_swarm_core::agent_retry::AgentLoopExit;
use codetether_verifier_state::{
    observation::Ticket, resolve_verifier_model_attempts, warn_if_self_review,
};
use std::{marker::PhantomData, path::Path, time::Duration};

/// Wall-clock time shared by every verifier model attempt of one verification.
const TIMEOUT: Duration = Duration::from_secs(600);

pub(super) async fn run<H: Host>(
    worker_model: Option<&str>,
    workspace: &Path,
    request: &VerificationRequest,
    ticket: &mut Ticket,
    coverage: Option<&crate::incremental::PreparedReview>,
) -> anyhow::Result<String> {
    let models = resolve_verifier_model_attempts(worker_model).await?;
    let mut bound = Bound::<H> {
        worker_model,
        workspace,
        request,
        ticket,
        coverage,
        host: PhantomData,
    };
    super::attempts::decide(models, TIMEOUT, &mut bound).await
}

/// A verification request bound to its worker model, workspace and observation.
struct Bound<'a, H> {
    worker_model: Option<&'a str>,
    workspace: &'a Path,
    request: &'a VerificationRequest,
    ticket: &'a mut Ticket,
    coverage: Option<&'a crate::incremental::PreparedReview>,
    host: PhantomData<fn() -> H>,
}

impl<H: Host> Attempt for Bound<'_, H> {
    async fn run(&mut self, candidate: &super::attempts::Candidate) -> anyhow::Result<String> {
        attempt::<H>(
            candidate,
            self.worker_model,
            self.workspace,
            self.request,
            &mut *self.ticket,
            self.coverage,
        )
        .await
    }
}

async fn attempt<H: Host>(
    candidate: &super::attempts::Candidate,
    worker_model: Option<&str>,
    workspace: &Path,
    request: &VerificationRequest,
    ticket: &mut Ticket,
    coverage: Option<&crate::incremental::PreparedReview>,
) -> anyhow::Result<String> {
    let requested = candidate.model.as_str();
    ticket.requested(requested.to_string());
    let (_providers, provider, model) = H::resolve(requested).await?;
    let resolved = provider.resolved_model_identity(&model);
    ticket.resolved(provider.name(), &resolved);
    warn_if_self_review(requested, worker_model);
    let tools = H::tools(workspace, &provider, &model);
    let id = ticket.id().to_string();
    tracing::info!(verifier = %id, provider = %provider.name(), model = %resolved,
        requested_model = %requested, claimed = request.claimed.as_str(), "Starting goal verifier");
    let (system, user) = super::prompts::build::<H>(workspace, &model, request, coverage)?;
    ticket
        .progress()
        .stage(codetether_verifier_state::observation::ReviewStage::ReviewStarted);
    match H::execute(Run {
        provider,
        model: &model,
        system: &system,
        user: &user,
        definitions: H::definitions(&tools),
        tools,
        max_steps: 40,
        timeout_secs: candidate.timeout_secs,
        id,
        workspace: workspace.to_path_buf(),
        progress: ticket.progress(),
    })
    .await?
    {
        (report, _, _, AgentLoopExit::Completed) => Ok(report),
        (_, _, _, exit) => anyhow::bail!("verifier stopped before a verdict: {exit:?}"),
    }
}
