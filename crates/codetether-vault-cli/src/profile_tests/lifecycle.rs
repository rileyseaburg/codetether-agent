//! Login pins identity; failed login preserves it; switching/logout removes it.
use super::{fixture, svid};
use crate::args::Login;
use codetether_secrets::login;

pub(super) async fn run() {
    let (address, server) = fixture::server().await;
    super::guided::run(&address).await;
    super::unified::run(&address).await;
    crate::settings::url(&address).unwrap();
    let file = svid::source();
    let args = svid::args(file.path());
    crate::login::run(Login::Spiffe(args.clone()))
        .await
        .unwrap();
    let saved = login::load().unwrap().unwrap();
    assert!(saved.token.is_none());
    let spiffe = saved.spiffe.unwrap();
    assert_eq!(spiffe.trust_domain, "example.org");
    assert_eq!(spiffe.spiffe_id, "spiffe://example.org/agent");
    crate::status::status().await.unwrap();
    let mut invalid = args.clone();
    invalid.trust_domain = Some("wrong.example".into());
    assert!(crate::login::run(Login::Spiffe(invalid)).await.is_err());
    assert_eq!(
        login::load().unwrap().unwrap().spiffe.unwrap().trust_domain,
        "example.org"
    );
    crate::login::run(Login::Token { stdin: true })
        .await
        .unwrap();
    let token_profile = login::load().unwrap().unwrap();
    assert!(token_profile.spiffe.is_none());
    assert_eq!(token_profile.token.as_deref(), Some("fixture-token"));
    crate::login::run(Login::Spiffe(args.clone()))
        .await
        .unwrap();
    crate::settings::logout().unwrap();
    let logged_out = login::load().unwrap().unwrap();
    assert!(logged_out.token.is_none() && logged_out.spiffe.is_none());
    crate::login::run(Login::Spiffe(args)).await.unwrap();
    crate::settings::url("https://different.example").unwrap();
    let moved = login::load().unwrap().unwrap();
    assert!(moved.token.is_none() && moved.spiffe.is_none());
    server.abort();
}
