//! Reconcile the latest boundary only for the same target, transcript and workspace.
use super::{Runner, files, tools};
pub(in super::super) fn restore(runner: &mut Runner<'_>) {
    let inner = &mut runner.inner;
    let Some(old) = &inner.session.metadata.local_checkpoint else {
        return;
    };
    if old.target != runner.inference.target
        || old.workspace != inner.workspace.cwd
        || old.messages > inner.session.message_count()
    {
        return;
    }
    tools::restore(&mut inner.model, &old.tools);
    if old.interrupted {
        let changed = files::changed(&inner.workspace.cwd, &old.files);
        runner.inference.resume = Some(format!(
            "Previous step interrupted at message {}. Review saved results and current files before continuing. Changed or unavailable tracked paths (sample): {changed:?}. {} commands were pending. Only currently listed handles are live. Check effects before retrying.",
            old.messages, old.pending
        ));
    }
}
