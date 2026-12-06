//! Shared thinking policy for GLM preserved, interleaved, and turn-level modes.
//!
//! GLM-5.4, GLM-5.3, and GLM-5.3-Flash use forced thinking and cannot be
//! disabled. Normal requests enable preserved thinking (`clear_thinking: false`)
//! so historical `reasoning_content` stays cache-coherent across turns.
mod config;
mod decision;
mod instruction;
pub use config::thinking_config_for_request;
pub use decision::{
    model_requires_thinking, should_disable_thinking_for_request,
    should_preserve_reasoning_for_request,
};
