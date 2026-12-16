//! Only completed successful edits contribute to the prompt's path count.
use super::classify;
use crate::Context;
use std::{collections::HashSet, path::Path, time::Instant};

#[test]
fn failed_and_pending_edits_do_not_count_as_changes() {
    let mut touched = HashSet::new();
    let mut context = Context {
        tool: "edit",
        input: &serde_json::json!({"path": "file.txt"}),
        cwd: Path::new("."),
        touched: &mut touched,
        auto_apply_edits: false,
    };
    for (success, pending) in [(false, false), (true, true)] {
        classify(&mut context, Instant::now(), success, "", None, pending);
        assert!(context.touched.is_empty());
    }
    classify(&mut context, Instant::now(), true, "", None, false);
    assert_eq!(context.touched.len(), 1);
}
