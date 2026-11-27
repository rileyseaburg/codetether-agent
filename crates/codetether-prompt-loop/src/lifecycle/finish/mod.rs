//! Ordered persistence, archival, notification and final-result construction.
//! [run] gates and retains corrections before saving and archiving, then corrects
//! live text before the done event. Original model responses remain in history.
//! [Host] supplies native persistence and evidence services.
mod host;
mod run;
pub use host::Host;
pub use run::run;
