//! Offline unit and local-socket tests for SearXNG LAN auto-detection.
use crate::searxng;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[test]
fn searxng_config_signature_validates_engines_categories_and_json_format() {
    let valid =
        r#"{"categories":["general"],"engines":[{"name":"ddg"}],"formats":["html","json"]}"#;
    assert!(searxng::is_searxng_config(200, valid));
    let no_formats_field = r#"{"categories":["general"],"engines":[]}"#;
    assert!(searxng::is_searxng_config(200, no_formats_field));
    let html_only = r#"{"categories":["general"],"engines":[],"formats":["html"]}"#;
    assert!(!searxng::is_searxng_config(200, html_only));
    assert!(!searxng::is_searxng_config(200, r#"{"status":"ok"}"#));
    assert!(!searxng::is_searxng_config(404, valid));
    assert!(!searxng::is_searxng_config(200, "<html>not json</html>"));
}

#[test]
fn searxng_candidates_mdns_matching_and_autodetect_flag() {
    assert!(searxng::autodetect_enabled_from(None));
    assert!(searxng::autodetect_enabled_from(Some("1")));
    assert!(searxng::autodetect_enabled_from(Some("true")));
    assert!(!searxng::autodetect_enabled_from(Some("0")));
    assert!(!searxng::autodetect_enabled_from(Some("false")));
    assert!(!searxng::autodetect_enabled_from(Some("OFF")));

    let list = searxng::collect_candidates(
        Some("http://192.168.50.90:8080/, http://searxng.local:8080"),
        true,
    );
    assert_eq!(list[0], "http://192.168.50.90:8080");
    assert!(
        list.iter()
            .any(|u| u == "http://searxng.searxng.svc.cluster.local:8080")
    );
    assert!(list.iter().any(|u| u == "http://searxng.local:8080"));
    assert_eq!(
        list.iter()
            .filter(|u| *u == "http://searxng.local:8080")
            .count(),
        1
    );

    assert!(searxng::is_searxng_mdns(
        searxng::SEARXNG_MDNS_SERVICE_TYPE,
        "x",
        "h",
        None
    ));
    assert!(searxng::is_searxng_mdns(
        "_http._tcp.local.",
        "SearXNG._http._tcp.local.",
        "h",
        None
    ));
    assert!(searxng::is_searxng_mdns(
        "_http._tcp.local.",
        "search",
        "node",
        Some("searxng")
    ));
    assert!(!searxng::is_searxng_mdns(
        "_http._tcp.local.",
        "printer",
        "hp.local",
        None
    ));

    let urls = searxng::service_urls(
        &[
            IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            IpAddr::V4(Ipv4Addr::new(192, 168, 50, 88)),
            IpAddr::V6(Ipv6Addr::LOCALHOST),
        ],
        8080,
        None,
    );
    assert_eq!(urls, vec!["http://192.168.50.88:8080", "http://[::1]:8080"]);
    assert_eq!(
        searxng::service_urls(&[IpAddr::V4(Ipv4Addr::new(192, 168, 50, 88))], 80, None),
        vec!["http://192.168.50.88"]
    );
}

async fn spawn_http_once(status: &str, body: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let status = status.to_string();
    tokio::spawn(async move {
        if let Ok((mut stream, _)) = listener.accept().await {
            let mut buf = [0u8; 512];
            let _ = stream.read(&mut buf).await;
            let resp = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes()).await;
        }
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn probe_first_selects_verified_searxng_over_non_searxng_servers() {
    let other = spawn_http_once("200 OK", r#"{"service":"unrelated"}"#).await;
    let html_only = spawn_http_once(
        "200 OK",
        r#"{"categories":["general"],"engines":[],"formats":["html"]}"#,
    )
    .await;
    let valid = spawn_http_once(
        "200 OK",
        r#"{"categories":["general"],"engines":[{"name":"ddg"}],"formats":["html","json"]}"#,
    )
    .await;
    let client = reqwest::Client::new();
    let found = searxng::probe_first(&client, vec![other, html_only, valid.clone()]).await;
    assert_eq!(found.as_deref(), Some(valid.as_str()));
}
