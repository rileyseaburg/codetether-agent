//! Parse questions accepted by the goal answer-review flow.

pub(super) fn parse(input: &str) -> Option<&str> {
    if let Some(rest) = input.strip_prefix("/ask") {
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        let question = rest.trim();
        if question.is_empty() {
            return None;
        }
        return Some(question);
    }
    let input = followup(input)?;
    let first = input
        .split_whitespace()
        .next()?
        .trim_end_matches('?')
        .to_ascii_lowercase();
    (input.ends_with('?')
        || matches!(
            first.as_str(),
            "why"
                | "what"
                | "how"
                | "where"
                | "when"
                | "which"
                | "who"
                | "is"
                | "are"
                | "was"
                | "were"
                | "does"
                | "did"
                | "explain"
        ))
    .then_some(input)
}

/// Plain follow-ups belong to an already-open answer-review conversation.
pub(super) fn followup(input: &str) -> Option<&str> {
    if input.is_empty() || input.starts_with('/') || input.starts_with('!') {
        return None;
    }
    Some(input)
}

#[cfg(test)]
#[path = "question_tests.rs"]
mod tests;
