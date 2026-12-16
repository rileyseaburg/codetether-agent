//! Keep the user's original edit targets stable across synthetic repair turns.
use super::BuildContext;
use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Default)]
pub(crate) struct BuildEvidence {
    pub(super) required: bool,
    pub(super) success: bool,
    pub(super) targets: Vec<(PathBuf, Option<(SystemTime, u64)>)>,
}

fn stamp(path: &Path) -> Option<(SystemTime, u64)> {
    let meta = path.metadata().ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

impl BuildEvidence {
    pub(super) fn capture(context: &BuildContext<'_>) -> Self {
        use codetether_build_policy as policy;
        if !policy::is_build_agent(context.agent) || context.tools.is_empty() {
            return Self::default();
        }
        let targets = policy::edit_targets(context.messages, context.cwd);
        Self {
            required: !targets.is_empty()
                || policy::build_request_requires_tool(context.messages, context.cwd),
            targets: targets
                .into_iter()
                .map(|p| {
                    let before = stamp(&p);
                    (p, before)
                })
                .collect(),
            ..Self::default()
        }
    }

    pub(super) fn missing(&self) -> bool {
        if self.targets.is_empty() {
            return self.required && !self.success;
        }
        !self.success || self.targets.iter().all(|(p, before)| stamp(p) == *before)
    }
}
