//! Recognize explanation requests submitted through an interactive question.
/// Whether a human reply should enter answer review instead of resuming work.
/// # Arguments
/// `reply` is the user's answer, not the assistant's question or tool metadata.
/// # Returns
/// True for questions and explicit requests for an explanation.
/// # Examples
/// ```
/// use codetether_goal_answer::requests_explanation;
/// assert!(requests_explanation("I asked you to explain why this is needed"));
/// assert!(!requests_explanation("Plan only"));
/// ```
pub fn requests_explanation(reply: &str) -> bool {
    super::question::parse(reply.trim()).is_some()
        || reply.split(|c: char| !c.is_alphabetic()).any(|word| {
            word.eq_ignore_ascii_case("explain") || word.eq_ignore_ascii_case("explanation")
        })
}

#[cfg(test)]
mod tests {
    #[test]
    fn dialog_correction_requests_a_pause_but_execution_choices_do_not() {
        for reply in [
            "it wasnt lost i asked you to explain why you need tthat srcipt and wha thcange sit is mamking",
            "instead of asking iof you can run eit expalin why yu need to and what change syou expect to see?",
            "Explanation only",
            "What will change?",
        ] {
            assert!(super::requests_explanation(reply), "{reply}");
        }
        for reply in [
            "Plan only",
            "Plan, then apply expected grant",
            "Yes",
            "Continue",
        ] {
            assert!(!super::requests_explanation(reply), "{reply}");
        }
    }
}
