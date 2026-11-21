//! Endpoint extraction from scoped mDNS addresses.
//!
//! IPv4 addresses keep their reachability ranking. Routable IPv6 addresses
//! follow LAN IPv4 as bracketed URLs, so an IPv6-only peer is still probed.
//! Link-local IPv6 is skipped: its zone identifier cannot be expressed in an
//! HTTP URL.

use crate::address::reachability_rank;
use mdns_sd::ScopedIp;
use std::{collections::HashSet, net::IpAddr};

pub(super) fn urls(addresses: &HashSet<ScopedIp>, port: u16, self_port: u16) -> Vec<String> {
    let mut ranked: Vec<(u8, String)> = addresses
        .iter()
        .map(ScopedIp::to_ip_addr)
        .filter(|address| !(port == self_port && address.is_loopback()))
        .filter_map(|address| Some((rank(address)?, url(address, port))))
        .collect();
    ranked.sort();
    ranked.into_iter().map(|(_, url)| url).collect()
}

/// Probe order for `address` (lower first); `None` means unusable.
fn rank(address: IpAddr) -> Option<u8> {
    match address {
        IpAddr::V4(v4) => Some(reachability_rank(v4)),
        IpAddr::V6(v6) if v6.is_unicast_link_local() || v6.is_unspecified() => None,
        IpAddr::V6(v6) if v6.is_loopback() => Some(2),
        IpAddr::V6(_) => Some(1),
    }
}

fn url(address: IpAddr, port: u16) -> String {
    match address {
        IpAddr::V4(v4) => format!("http://{v4}:{port}"),
        IpAddr::V6(v6) => format!("http://[{v6}]:{port}"),
    }
}

#[cfg(test)]
#[path = "resolved_addresses_tests.rs"]
mod tests;
