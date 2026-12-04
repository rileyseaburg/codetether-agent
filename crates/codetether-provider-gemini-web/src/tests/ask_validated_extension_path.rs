//! Offline tests for the retry decision behind `ask_validated`.
//!
//! No request is sent here: these pin which prompt each retry carries and
//! when the exchange must fail instead.
use crate::methods::protocol_retry::Retry;
use crate::prompt;

const PROMPT: &str = "User: list the files";
const REFUSAL: &str = "I can't use Google Calendar because required Gmail settings are off. \
                       Turn on these settings to continue.";
const REFUSAL_ERROR: &str = "response triggered a built-in Google extension";
const MALFORMED: &str = "<tool_call>{not json}</tool_call>";
const MALFORMED_ERROR: &str = "tool call arguments must be a JSON object";

fn first(rejected: &str, error: &str) -> Retry {
    Retry::after(None, PROMPT, rejected, error).expect("the first rejection is always retried")
}

/// B1: an extension refusal on the first response gets the extension-free suffix.
#[test]
fn first_extension_refusal_gets_extension_free_retry() {
    let retry = first(REFUSAL, REFUSAL_ERROR);
    assert_eq!(retry.prompt, prompt::retry_after_extension_refusal(PROMPT));
    assert!(!retry.prompt.to_ascii_lowercase().contains("calendar"));
    assert!(!retry.prompt.contains(REFUSAL_ERROR));
}

/// B2: any other protocol failure keeps the generic retry that echoes the error.
#[test]
fn other_protocol_failure_keeps_generic_retry() {
    let retry = first(MALFORMED, MALFORMED_ERROR);
    assert_eq!(retry.prompt, prompt::retry(PROMPT, MALFORMED_ERROR));
    assert!(retry.prompt.contains("Previous response rejected"));
}

/// B3: a refusal arriving after a generic retry earns exactly one more attempt.
#[test]
fn refusal_after_generic_retry_gets_one_extension_free_attempt() {
    let second = Retry::after(
        Some(first(MALFORMED, MALFORMED_ERROR)),
        PROMPT,
        REFUSAL,
        REFUSAL_ERROR,
    )
    .expect("a refusal after a generic retry is retried once");
    assert_eq!(second.prompt, prompt::retry_after_extension_refusal(PROMPT));
    assert!(!second.prompt.to_ascii_lowercase().contains("calendar"));
}

/// B4: a refusal on the extension-free retry ends the exchange.
#[test]
fn refusal_on_extension_free_retry_ends_exchange() {
    assert!(
        Retry::after(
            Some(first(REFUSAL, REFUSAL_ERROR)),
            PROMPT,
            REFUSAL,
            REFUSAL_ERROR
        )
        .is_none()
    );
}

/// Unchanged: a second ordinary protocol failure still ends the exchange.
#[test]
fn second_protocol_failure_ends_exchange() {
    assert!(
        Retry::after(
            Some(first(MALFORMED, MALFORMED_ERROR)),
            PROMPT,
            MALFORMED,
            MALFORMED_ERROR
        )
        .is_none()
    );
}

/// The third request is always the last one.
#[test]
fn third_request_is_the_last() {
    let second = Retry::after(
        Some(first(MALFORMED, MALFORMED_ERROR)),
        PROMPT,
        REFUSAL,
        REFUSAL_ERROR,
    )
    .unwrap();
    assert!(Retry::after(Some(second.clone()), PROMPT, REFUSAL, REFUSAL_ERROR).is_none());
    assert!(Retry::after(Some(second), PROMPT, MALFORMED, MALFORMED_ERROR).is_none());
}
