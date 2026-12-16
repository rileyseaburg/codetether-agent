//! Coverage for the first-party OpenAI API listing memory.

use super::{preferred_from, preferred_model, store};

fn listed(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

#[test]
fn preferred_from_returns_the_first_preferred_model_present() {
    let mixed = listed(&["o3", "gpt-6.3-astra", "text-embedding-3-small"]);
    assert_eq!(preferred_from(&mixed), Some("gpt-6.3-astra"));
    assert_eq!(preferred_from(&listed(&["gpt-4o", "o1"])), None);
    assert_eq!(preferred_from(&[]), None);
}

#[test]
fn stored_listing_decides_the_preferred_model() {
    // One test runs every global-state step so parallel tests cannot interleave stores.
    assert_eq!(preferred_model(), None);
    store(listed(&[
        "text-embedding-3-small",
        "gpt-6.3-astra",
        "gpt-4o",
    ]));
    assert_eq!(preferred_model(), Some("gpt-6.3-astra"));
    store(listed(&["gpt-4o", "o1"]));
    assert_eq!(preferred_model(), None);
}
