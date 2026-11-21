//! Local peer advertisement and discovery startup.
//!
//! UDP discovery starts first; the shared intake runs whether or not mDNS starts.
use super::*;
mod advertise;
mod run;
mod udp;
use advertise::start as start_mdns;
pub(super) use run::start;
use udp::start as start_lan;
