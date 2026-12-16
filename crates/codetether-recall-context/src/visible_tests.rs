//! Only an exact re-rendering of live messages marks evidence as already present.
use super::visible::already_in;
use codetether_provider_core::{ContentPart, Message, Role};
use codetether_recall_index::render_excerpt;
use codetether_session_recall::RecallHit;

fn message(text: &str) -> Message {
    Message {
        role: Role::User,
        content: vec![ContentPart::Text { text: text.into() }],
    }
}

fn hit(start: usize, end: usize, excerpt: String) -> RecallHit {
    RecallHit {
        session_id: "session".into(),
        title: None,
        start,
        end,
        score: 1.0,
        excerpt,
    }
}

#[test]
fn a_hit_rendered_from_the_transcript_is_already_present() {
    let messages = [message("first"), message("second"), message("third")];
    let excerpt = render_excerpt(&messages[1..3], 4);
    assert!(already_in(&messages, &hit(4, 6, excerpt)));
}

#[test]
fn the_same_hit_is_not_present_once_those_messages_left() {
    let excerpt = render_excerpt(&[message("second"), message("third")], 4);
    let messages = [message("first"), message("later")];
    assert!(!already_in(&messages, &hit(4, 6, excerpt.clone())));
    // Partial overlap is no proof either: only "second" is still present.
    let messages = [message("second"), message("later")];
    assert!(!already_in(&messages, &hit(4, 6, excerpt)));
}

#[test]
fn a_hit_that_matches_no_run_stays_injectable() {
    let messages = [message("only")];
    let excerpt = render_excerpt(&messages, 0);
    let edited = excerpt.replace("only", "edited");
    assert!(
        !already_in(&messages, &hit(0, 0, excerpt.clone())),
        "empty range"
    );
    assert!(
        !already_in(&messages, &hit(1, 0, excerpt.clone())),
        "end before start"
    );
    assert!(
        !already_in(&messages, &hit(0, 2, excerpt.clone())),
        "longer than the transcript"
    );
    assert!(!already_in(&messages, &hit(0, 1, edited)), "edited text");
    assert!(!already_in(&[], &hit(0, 1, excerpt)), "empty transcript");
}
