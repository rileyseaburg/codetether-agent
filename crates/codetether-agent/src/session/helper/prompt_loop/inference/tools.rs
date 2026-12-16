//! Restore previously discovered names only through the current allowed catalog.
use super::{super::model::ModelState, Runner};
mod selection;

pub(super) fn names(model: &ModelState) -> Vec<String> {
    selection::extras(&model.step.advertised_tool_definitions, &model.advertised)
}

pub(super) fn restore(model: &mut ModelState, names: &[String]) {
    if !selection::automatic(&model.step.advertised_tool_definitions) {
        return;
    }
    let selected = selection::available(&model.tools, names);
    model
        .advertised
        .extend(crate::runtime_policy::require_justification_in_ask_mode(
            selected,
        ));
}

pub(super) fn refresh(runner: &mut Runner<'_>, active: bool) {
    let inner = &mut runner.inner;
    let model = &mut inner.model;
    let base = &model.step.advertised_tool_definitions;
    if !selection::automatic(base) {
        return;
    }
    let mut names = names(model);
    model.advertised.clone_from(base);
    if active && !names.iter().any(|s| s == "session_task") {
        names.insert(0, "session_task".to_owned());
    }
    if !inner.session.commands.pending().is_empty() {
        names.push("write_stdin".to_owned());
    }
    restore(model, &names);
}
