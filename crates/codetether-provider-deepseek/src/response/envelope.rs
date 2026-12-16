//! Streaming choices and optional usage or API error frames.
use super::{message::Delta, usage::DsUsage};
use crate::transport::DsErrorDetail;
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Frame {
    #[serde(default)]
    pub choices: Vec<Choice>,
    pub usage: Option<DsUsage>,
    pub error: Option<DsErrorDetail>,
}

#[derive(Deserialize)]
pub(super) struct Choice {
    #[serde(default)]
    pub delta: Delta,
    pub finish_reason: Option<String>,
}
