//! Prompt-time recall injection before the first provider request.

use super::visible::already_in;
use codetether_provider_core::{ContentPart, Message, Role};

const PREFETCH_LIMIT: usize = 3;
const PREFETCH_MINIMUM_SCORE: f32 = 0.45;

/// Prepare automatic evidence from this session when prior context is allowed.
/// Shared workspace membership never authorizes automatic cross-session recall;
/// callers can use the explicit session_recall tool for that purpose.
/// # Arguments
/// Receives the current session view and native recall query host.
/// # Returns
/// A system message with up to three evidence hits that the transcript no
/// longer carries, or None when denied, missing query inputs, search fails,
/// no evidence is found, or every hit is still visible in the transcript.
/// # Examples
/// ```no_run
/// # async fn example(source: &impl codetether_recall_context::Source, host: &impl codetether_recall_query::Host) {
/// let evidence = codetether_recall_context::message(source, host).await;
/// # }
/// ```
pub async fn message<S: crate::Source, H: codetether_recall_query::Host>(
    session: &S,
    host: &H,
) -> Option<Message> {
    if !session.prior_context_allowed() {
        return None;
    }
    let workspace = session.workspace()?;
    let query = codetether_context_policy::transcript::latest_user_text(session.messages())?;
    let hits = codetether_recall_query::run(
        workspace,
        &query,
        codetether_recall_query::SearchOptions {
            session_id: Some(session.id()),
            excluded_session: None,
            limit: PREFETCH_LIMIT,
            minimum_score: PREFETCH_MINIMUM_SCORE,
        },
        host,
    )
    .await
    .ok()?;
    let hits: Vec<_> = hits
        .into_iter()
        .filter(|hit| !already_in(session.messages(), hit))
        .collect();
    if hits.is_empty() {
        return None;
    }
    Some(Message {
        role: Role::System,
        content: vec![ContentPart::Text {
            text: codetether_session_recall::render::evidence(
                &hits,
                "Earlier evidence from this session retrieved locally before this request. Use only when relevant and retain its provenance:",
            ),
        }],
    })
}
