use anyhow::Result;
use async_trait::async_trait;
use codetether_provider_core::{ContentPart, Message, Role};
use codetether_run_checkpoint::{RunCheckpoint, storage::Storage};
use codetether_run_resume::RunSession;
use codetether_session_events::{SessionEvent, SessionResult};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

mod attempt;
mod run;
mod state;
mod storage;
pub use state::Session;
