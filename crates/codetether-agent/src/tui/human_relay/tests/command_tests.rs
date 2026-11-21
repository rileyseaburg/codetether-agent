//! Verify `/human-relay` (`/hr`) slash command and provider-selection precedence.

use crate::{
    session::Session,
    tui::{app::state::App, human_relay::command},
};
use codetether_provider_policy::{choose_default_provider, default_model_for_provider};

#[test]
fn provider_policy_prefers_automated_providers_over_human_relay() {
    assert_eq!(
        choose_default_provider(&["human-relay", "vertex_anthropic"]),
        Some("vertex_anthropic")
    );
    assert_eq!(
        choose_default_provider(&["human-relay"]),
        Some("human-relay")
    );
    assert_eq!(default_model_for_provider("human-relay"), "human-relay");
}

#[tokio::test]
async fn slash_command_switches_session_model_to_human_relay() {
    let mut app = App::default();
    let mut session = Session::new().await.expect("session");
    assert!(command::run(&mut app, &mut session, "/human-relay").await);
    assert_eq!(
        session.metadata.model.as_deref(),
        Some("human-relay/human-relay")
    );
    assert!(command::run(&mut app, &mut session, "/hr chatgpt").await);
    assert_eq!(
        session.metadata.model.as_deref(),
        Some("human-relay/chatgpt")
    );
}
