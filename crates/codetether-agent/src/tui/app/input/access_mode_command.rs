//! Frontend session and callback selection for access-mode commands.
mod inner {
    codetether_settings_policy::declare_frontend_access_command!(
        crate::tui::app::state::App,
        crate::session::Session,
        crate::provider::ProviderRegistry,
        crate::config::Config,
        crate::tui::chat::message::ChatMessage,
        crate::tui::chat::message::MessageType;
        crate::tui::app::model_picker::verifier_command,
        crate::tui::app::input::approval_command::release_all,
    );
}

pub(super) async fn run(
    app: &mut crate::tui::app::state::App,
    cwd: &std::path::Path,
    session: &mut crate::session::Session,
    registry: Option<&std::sync::Arc<crate::provider::ProviderRegistry>>,
    prompt: &str,
) -> bool {
    if crate::tui::human_relay::command::run(app, session, prompt).await {
        return true;
    }
    inner::run(app, cwd, session, registry, prompt).await
}
