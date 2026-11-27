//! Native human-only goal inspection and confirmed lifecycle controls.
mod actions;
mod blocked;
mod confirmation;
mod controls;
mod correction;
mod correction_paste;
mod correction_save;
mod correction_submit;
mod evidence;
mod feedback;
mod keys;
mod load;
mod notification;
mod opening;
mod poll;
mod render;
mod save;
pub(crate) use blocked::BlockedGoals;
use codetether_goal_core::{Goal, GoalEditAction};
pub(crate) use correction_paste::paste;
pub(crate) use keys::handle;
pub(crate) use load::open;
pub(crate) use poll::poll;
pub(crate) use render::render;

pub(crate) struct Panel {
    session: String,
    goal: Option<Goal>,
    text: String,
    scroll: u16,
    pending: Option<GoalEditAction>,
    notice: String,
    correction: Option<String>,
}

#[cfg(test)]
mod tests;
