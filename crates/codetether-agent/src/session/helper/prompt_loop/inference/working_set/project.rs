//! Use the same derivation pipeline for initial packing and cache invalidation.
use super::{DerivePolicy, DerivedContext, Runner};
use crate::session::derive_with_policy;
use anyhow::Result;

pub(in super::super::super) async fn derive(
    runner: &mut Runner<'_>,
    policy: DerivePolicy,
    keep: Option<usize>,
) -> Result<DerivedContext> {
    if let Some(context) = super::reuse(runner, policy, keep) {
        return Ok(context);
    }
    let (selected, reserve) = super::for_pack(runner, policy, keep);
    let result = match project(runner, selected, keep).await {
        Err(_) if reserve => return project(runner, policy, keep).await,
        other => other?,
    };
    if reserve {
        remember(runner, &result);
    }
    Ok(result)
}

async fn project(
    runner: &Runner<'_>,
    policy: DerivePolicy,
    keep: Option<usize>,
) -> Result<DerivedContext> {
    derive_with_policy(
        runner.inner.session,
        runner.inner.model.provider.clone(),
        &runner.inner.model.model_id,
        &runner.inner.model.system_prompt,
        &runner.inner.model.advertised,
        runner.inner.events.as_ref(),
        policy,
        keep,
    )
    .await
}

fn remember(runner: &mut Runner<'_>, result: &DerivedContext) {
    if result.compressed
        && let Some(identity) = super::identity::key(runner.inner.session, result.origin_len)
    {
        runner.inference.packed = Some(super::Packed {
            identity,
            context: result.clone(),
        });
    }
}
