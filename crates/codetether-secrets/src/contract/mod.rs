//! Provider storage and manager contracts using localhost-only Vault responses.
use crate::*;
mod approle;
mod failures;
mod fixture;
mod global;
mod kubernetes;
mod provider_discovery;
mod reads;
mod response;
mod retry;
mod saved_recovery;
mod serialization;
mod spiffe_profile;
mod strict_reads;
mod token_file;
mod writes;
