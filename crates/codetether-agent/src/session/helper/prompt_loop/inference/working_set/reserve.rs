//! Compact slightly below the ceiling to allow several append-only tool rounds.
use super::{DerivePolicy, Runner, enabled, estimate_request_tokens};

pub(in super::super::super) fn for_pack(
    runner: &Runner<'_>,
    policy: DerivePolicy,
    keep: Option<usize>,
) -> (DerivePolicy, bool) {
    let DerivePolicy::Incremental { budget_tokens } = policy else {
        return (policy, false);
    };
    if !enabled(runner) || keep.is_some() || runner.inference.pressure {
        return (policy, false);
    }
    let inner = &runner.inner;
    let model = &inner.model;
    let history = &inner.session.messages[..];
    let estimate =
        |messages: &[_]| estimate_request_tokens(&model.system_prompt, messages, &model.advertised);
    if estimate(history) <= budget_tokens {
        return (policy, false);
    }
    let mut header = Vec::new();
    codetether_context_dispatch::prepend_state_header(inner.session, &mut header);
    let recent = &history[history.len().saturating_sub(6)..];
    let mandatory = estimate(&header).saturating_add(
        codetether_request_tokens::estimate_tokens_for_messages(recent),
    );
    let room = (budget_tokens / 5).min(budget_tokens.saturating_sub(mandatory));
    (
        DerivePolicy::Incremental {
            budget_tokens: budget_tokens - room,
        },
        room > 0,
    )
}
