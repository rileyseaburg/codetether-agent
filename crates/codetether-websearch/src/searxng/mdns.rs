//! Bounded mDNS / DNS-SD browsing for SearXNG instances on the local network.
use mdns_sd::{ScopedIp, ServiceDaemon, ServiceEvent};
use std::{
    net::IpAddr,
    time::{Duration, Instant},
};

/// Dedicated mDNS service type for advertising SearXNG on the LAN.
pub const SEARXNG_MDNS_SERVICE_TYPE: &str = "_searxng._tcp.local.";

const HTTP_MDNS_SERVICE_TYPE: &str = "_http._tcp.local.";
const MDNS_WINDOW: Duration = Duration::from_millis(400);

/// Browse mDNS briefly for advertised SearXNG endpoints on the LAN.
pub(crate) async fn discover() -> Vec<String> {
    tokio::task::spawn_blocking(browse_sync)
        .await
        .unwrap_or_default()
}

fn browse_sync() -> Vec<String> {
    let Ok(daemon) = ServiceDaemon::new() else {
        return Vec::new();
    };
    let mut urls = Vec::new();
    let deadline = Instant::now() + MDNS_WINDOW;
    let receivers: Vec<_> = [SEARXNG_MDNS_SERVICE_TYPE, HTTP_MDNS_SERVICE_TYPE]
        .into_iter()
        .filter_map(|ty| daemon.browse(ty).ok().map(|rx| (ty, rx)))
        .collect();
    while Instant::now() < deadline {
        for (ty, rx) in &receivers {
            while let Ok(event) = rx.try_recv() {
                if let ServiceEvent::ServiceResolved(info) = event {
                    let fullname = info.get_fullname();
                    let host = info.get_hostname();
                    let svc = info
                        .get_property_val_str("service")
                        .or_else(|| info.get_property_val_str("app"));
                    if is_searxng_mdns(ty, fullname, host, svc) {
                        let scheme = info.get_property_val_str("scheme");
                        let addrs: Vec<IpAddr> = info
                            .get_addresses()
                            .iter()
                            .map(ScopedIp::to_ip_addr)
                            .collect();
                        for url in service_urls(&addrs, info.get_port(), scheme) {
                            super::config::push_unique(&mut urls, &url);
                        }
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let _ = daemon.shutdown();
    urls
}

pub(crate) fn is_searxng_mdns(
    service_type: &str,
    fullname: &str,
    hostname: &str,
    txt_service: Option<&str>,
) -> bool {
    service_type == SEARXNG_MDNS_SERVICE_TYPE
        || fullname.to_ascii_lowercase().contains("searxng")
        || hostname.to_ascii_lowercase().contains("searxng")
        || txt_service.is_some_and(|v| v.eq_ignore_ascii_case("searxng"))
}

pub(crate) fn service_urls(addrs: &[IpAddr], port: u16, scheme: Option<&str>) -> Vec<String> {
    let scheme = scheme.unwrap_or(if port == 443 { "https" } else { "http" });
    let mut out = Vec::new();
    for ip in addrs {
        if ip.is_unspecified()
            || ip.is_multicast()
            || matches!(ip, IpAddr::V6(v6) if v6.is_unicast_link_local())
        {
            continue;
        }
        let host = match ip {
            IpAddr::V4(v4) => v4.to_string(),
            IpAddr::V6(v6) => format!("[{v6}]"),
        };
        let url = match (scheme, port) {
            ("http", 80) | ("https", 443) => format!("{scheme}://{host}"),
            _ => format!("{scheme}://{host}:{port}"),
        };
        super::config::push_unique(&mut out, &url);
    }
    out
}
