//! Ratatui overlay and terminal input dispatch for the Human Relay dialog.

mod coords;
mod footer;
mod header;
mod input;
mod plain_keys;
mod prompt_pane;
mod render;
mod response_pane;
mod shortcuts;

pub use input::{handle_key, paste};
pub use render::render_pending;
