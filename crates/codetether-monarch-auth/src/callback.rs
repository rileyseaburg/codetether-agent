//! A bounded loopback-only OAuth callback; invalid requests cannot consume state.

use anyhow::{Result, anyhow, bail, ensure};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::{RngCore, rngs::OsRng};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, time::Duration};
use subtle::ConstantTimeEq;
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}, time::timeout};
use url::Url;

pub(crate) fn random_secret() -> Result<String> {
    let mut bytes = [0u8; 32];
    OsRng.try_fill_bytes(&mut bytes).map_err(|_| anyhow!("OS randomness unavailable"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

pub(crate) fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

enum Callback {
    Code(String),
    Denied,
}

fn parse(request: &str, authority: &str, state: &str) -> Result<Callback> {
    let mut lines = request.split("\r\n");
    let parts: Vec<_> = lines.next().unwrap_or_default().split_whitespace().collect();
    ensure!(parts.len() == 3 && parts[0] == "GET" && parts[2] == "HTTP/1.1", "Invalid callback request");
    ensure!(parts[1].starts_with("/callback?") && !parts[1].contains('#'), "Invalid callback path");
    let hosts: Vec<_> = lines.filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.eq_ignore_ascii_case("host")).collect();
    ensure!(hosts.len() == 1 && hosts[0].1.trim() == authority, "Invalid callback host");
    let url = Url::parse(&format!("http://{authority}{}", parts[1])).map_err(|_| anyhow!("Invalid callback URL"))?;
    let mut values = HashMap::new();
    for (key, value) in url.query_pairs() {
        ensure!(values.insert(key.into_owned(), value.into_owned()).is_none(), "Duplicate callback parameter");
    }
    let supplied = values.get("state").ok_or_else(|| anyhow!("Missing callback state"))?;
    ensure!(bool::from(supplied.as_bytes().ct_eq(state.as_bytes())), "Invalid callback state");
    if let Some(issuer) = values.get("iss") {
        ensure!(issuer == crate::discovery::ISSUER, "Invalid callback issuer");
    }
    if values.contains_key("error") {
        ensure!(!values.contains_key("code"), "Ambiguous callback response");
        return Ok(Callback::Denied);
    }
    let code = values.remove("code").ok_or_else(|| anyhow!("Missing authorization code"))?;
    ensure!(!code.is_empty() && code.len() <= 4096 && !code.chars().any(char::is_control), "Invalid authorization code");
    Ok(Callback::Code(code))
}

async fn read_request(stream: &mut TcpStream) -> Result<String> {
    let mut bytes = Vec::new();
    let mut chunk = [0; 1024];
    loop {
        let count = stream.read(&mut chunk).await.map_err(|_| anyhow!("Callback read failed"))?;
        ensure!(count != 0 && bytes.len() + count <= 8192, "Invalid callback request size");
        bytes.extend_from_slice(&chunk[..count]);
        if bytes.windows(4).any(|w| w == b"\r\n\r\n") {
            return String::from_utf8(bytes).map_err(|_| anyhow!("Invalid callback encoding"));
        }
    }
}

pub(crate) async fn receive(listener: TcpListener, state: &str) -> Result<String> {
    let authority = listener.local_addr().map_err(|_| anyhow!("Loopback address unavailable"))?.to_string();
    timeout(Duration::from_secs(300), async {
        loop {
            let (mut stream, peer) = listener.accept().await.map_err(|_| anyhow!("Callback listener failed"))?;
            if !peer.ip().is_loopback() { continue; }
            let parsed = match timeout(Duration::from_secs(3), read_request(&mut stream)).await {
                Ok(Ok(request)) => parse(&request, &authority, state),
                _ => continue,
            };
            let (status, body) = match &parsed {
                Ok(Callback::Code(_)) => ("200 OK", "Authorization received. Return to CodeTether to finish connecting."),
                Ok(Callback::Denied) => ("400 Bad Request", "Authorization was denied. Return to CodeTether."),
                Err(_) => ("400 Bad Request", "Invalid authorization callback."),
            };
            let response = format!("HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len());
            let _ = timeout(Duration::from_secs(2), stream.write_all(response.as_bytes())).await;
            match parsed {
                Ok(Callback::Code(code)) => return Ok(code),
                Ok(Callback::Denied) => bail!("Monarch authorization was denied"),
                Err(_) => continue,
            }
        }
    }).await.map_err(|_| anyhow!("Monarch login timed out; retry login-monarch"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_matches_rfc7636_vector() {
        assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let a = random_secret().unwrap();
        assert_eq!(a.len(), 43);
        assert_ne!(a, random_secret().unwrap());
    }

    #[test]
    fn rejects_state_replay_ambiguity_host_and_issuer() {
        let request = |query: &str| format!("GET /callback?{query} HTTP/1.1\r\nHost: 127.0.0.1:4567\r\n\r\n");
        assert!(matches!(parse(&request("state=expected&code=abc"), "127.0.0.1:4567", "expected"), Ok(Callback::Code(_))));
        for query in ["code=abc", "state=wrong&code=abc", "state=expected&state=expected&code=abc", "state=expected&code=abc&error=denied", "state=expected&code=abc&iss=https://evil.test", "state=expected&code="] {
            assert!(parse(&request(query), "127.0.0.1:4567", "expected").is_err());
        }
        assert!(parse(&request("state=expected&code=abc"), "evil.test", "expected").is_err());
        assert!(matches!(parse(&request("state=expected&error=denied"), "127.0.0.1:4567", "expected"), Ok(Callback::Denied)));
    }
}