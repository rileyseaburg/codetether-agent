//! Stable snapshot manifest, distinct from the live-source reuse manifest.
use crate::{Digest, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    pub content: Digest,
    pub mode: u32,
}
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Descriptor {
    pub version: u8,
    pub source: PathBuf,
    pub environment: String,
    pub toolchain: String,
    pub policy: String,
    pub files: BTreeMap<PathBuf, Entry>,
}
impl Descriptor {
    pub fn digest(&self) -> Result<Digest> {
        Digest::record("review-snapshot-v1", self)
    }
}
pub(super) struct Captured {
    pub descriptor: Descriptor,
    pub bytes: BTreeMap<PathBuf, Vec<u8>>,
}
