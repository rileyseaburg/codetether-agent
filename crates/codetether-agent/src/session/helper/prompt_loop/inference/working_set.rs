//! Leave room for tool rounds after compaction and extend only an unchanged projection.
use super::{DerivePolicy, Runner, enabled};
use crate::session::DerivedContext;
use codetether_request_tokens::estimate_request_tokens;
mod identity;
mod project;
pub(in super::super) use project::derive;
mod reserve;
pub(in super::super) use reserve::for_pack;
mod tail;

pub(super) struct Packed {
    identity: [u8; 32],
    context: DerivedContext,
}

pub(in super::super) fn reuse(
    runner: &mut Runner<'_>,
    policy: DerivePolicy,
    keep: Option<usize>,
) -> Option<DerivedContext> {
    let packed = runner.inference.packed.take()?;
    let DerivePolicy::Incremental { budget_tokens } = policy else {
        return None;
    };
    if keep.is_some() || !enabled(runner) || runner.inference.pressure {
        return None;
    }
    let start = packed.context.origin_len;
    let inner = &runner.inner;
    let suffix = inner.session.messages.get(start..)?;
    if suffix.len() > 16
        || !tail::complete(suffix)
        || identity::key(inner.session, start)? != packed.identity
    {
        return None;
    }
    let mut context = packed.context.clone();
    tail::extend(&mut context, suffix);
    let model = &inner.model;
    if estimate_request_tokens(&model.system_prompt, &context.messages, &model.advertised)
        > budget_tokens
    {
        return None;
    }
    tracing::debug!(appended = suffix.len(), "Local working set reused");
    runner.inference.packed = Some(packed);
    Some(context)
}
