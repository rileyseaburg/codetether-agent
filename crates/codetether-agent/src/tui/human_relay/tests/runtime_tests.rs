//! Verify async `runtime::ask`, mode toggling, empty-submit guard, and dismissal.

use crate::tui::human_relay::{PromptMode, RelayAction, RelayError, runtime, view};

#[tokio::test]
async fn ask_waits_for_pasted_response_and_toggles_mode() {
    let task = tokio::spawn(runtime::scope("hr-sess-1".into(), async {
        runtime::ask("delta text".into(), "full context text".into()).await
    }));
    while runtime::pending("hr-sess-1").is_none() {
        tokio::task::yield_now().await;
    }
    assert!(runtime::waiting(Some("hr-sess-1")));
    assert!(!runtime::act("hr-sess-1", RelayAction::Submit) || runtime::waiting(Some("hr-sess-1")));
    runtime::act("hr-sess-1", RelayAction::TogglePromptMode);
    let snap = runtime::pending("hr-sess-1").unwrap();
    assert_eq!(snap.mode, PromptMode::FullContext);
    assert_eq!(snap.active_prompt(), "full context text");

    assert!(view::paste(Some("hr-sess-1"), "ChatGPT reply\r\nline 2"));
    runtime::act("hr-sess-1", RelayAction::Submit);

    let result = task.await.unwrap().unwrap();
    assert_eq!(result, "ChatGPT reply\nline 2");
    assert!(!runtime::waiting(Some("hr-sess-1")));
}

#[tokio::test]
async fn dismiss_returns_cancelled_error() {
    let task = tokio::spawn(runtime::scope("hr-cancel".into(), async {
        runtime::ask("p".into(), "f".into()).await
    }));
    while runtime::pending("hr-cancel").is_none() {
        tokio::task::yield_now().await;
    }
    assert!(runtime::dismiss("hr-cancel"));
    assert_eq!(task.await.unwrap(), Err(RelayError::Cancelled));
}
