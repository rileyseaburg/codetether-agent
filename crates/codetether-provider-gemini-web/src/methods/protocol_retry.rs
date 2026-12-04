//! Which corrective prompt the next validated-protocol request carries, and
//! when the exchange must fail instead.
//!
//! [`Retry::after`] is the single decision point behind `ask_validated`: it
//! sees the previous request (if any) and the rejected response, and returns
//! the next request or `None` once the exchange is out of attempts.

use crate::prompt;
use codetether_gemini_web_protocol::tool_validation::extension_guard::is_extension_refusal;

/// One corrective request: the prompt to send and whether it already carries
/// the extension-free suffix from [`prompt::retry_after_extension_refusal`].
#[derive(Debug, Clone)]
pub(crate) struct Retry {
    /// The full prompt for the next request.
    pub(crate) prompt: String,
    /// `true` once the extension-free suffix has been spent.
    pub(crate) extension_free: bool,
}

impl Retry {
    /// Decide the next request after `rejected` failed validation with `error`.
    ///
    /// The first rejection is always retried once. A rejection of the generic
    /// retry earns one more request only when it is a built-in extension
    /// refusal, the one fault the generic retry cannot fix; the extension-free
    /// retry is always the last request.
    pub(crate) fn after(
        previous: Option<Retry>,
        original: &str,
        rejected: &str,
        error: &str,
    ) -> Option<Retry> {
        // Classified on the raw response: `extract` rejects stray markup or
        // forged results before its own guard runs, so such a refusal still
        // routes to the extension-free suffix, the safer correction either way.
        let refusal = is_extension_refusal(rejected);
        match previous {
            None => Some(Self::new(original, rejected, error, refusal)),
            Some(last) if last.extension_free => None,
            Some(_) if refusal => Some(Self::new(original, rejected, error, refusal)),
            Some(_) => None,
        }
    }

    /// Build the request for `rejected`, choosing the suffix via [`prompt::correction`].
    fn new(original: &str, rejected: &str, error: &str, refusal: bool) -> Retry {
        Retry {
            prompt: prompt::correction(original, rejected, error),
            extension_free: refusal,
        }
    }
}
