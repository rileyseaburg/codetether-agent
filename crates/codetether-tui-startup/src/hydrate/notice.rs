//! Startup history and policy notices.
use super::{Host, Session};
use codetether_session_resume::SessionLoadOutcome;
pub(super) fn session_banner<S: Session>(outcome: &SessionLoadOutcome, host: &mut impl Host<S>) {
    if let Some(message) = outcome.banner() {
        host.push_system(message);
        host.scroll_to_bottom();
    }
}
pub(super) fn policy_notice<S: Session>(host: &mut impl Host<S>, policy: &str) {
    let content = format!("Execution policy: {policy}");
    host.push_system(content);
    host.scroll_to_bottom();
}
pub(super) fn identity_notice<S: Session>(host: &mut impl Host<S>) {
    present_identity(codetether_secrets::login::onboarding::notice(), |message| {
        host.push_system(message);
        host.scroll_to_bottom();
    });
}

fn present_identity(message: Option<&str>, mut present: impl FnMut(String)) {
    if let Some(message) = message {
        present(message.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::present_identity;

    #[test]
    fn identity_onboarding_tui_presents_only_selected_notice() {
        let mut messages = Vec::new();
        present_identity(None, |message| messages.push(message));
        assert!(messages.is_empty());
        let notice = "Vault identity setup:\n  codetether vault identity init --method spiffe";
        present_identity(Some(notice), |message| messages.push(message));
        assert_eq!(messages, [notice]);
    }
}
