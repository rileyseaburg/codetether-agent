//! Bounded, non-redirecting HTTPS requests and strictly pinned OAuth discovery.

use anyhow::{Result, anyhow, ensure};
use reqwest::{Client, Response};
use serde::{Deserialize, de::DeserializeOwned};
use std::time::Duration;

pub(crate) const ISSUER: &str = "https://api.monarch.com";
pub(crate) const RESOURCE: &str = "https://api.monarch.com/mcp";
pub(crate) const AUTHORIZE: &str = "https://api.monarch.com/oauth/authorize/";
pub(crate) const TOKEN: &str = "https://api.monarch.com/oauth/token/";
pub(crate) const REGISTER: &str = "https://api.monarch.com/oauth/register";
pub(crate) const REVOKE: &str = "https://api.monarch.com/oauth/revoke/";

#[derive(Deserialize)]
struct ResourceMetadata {
    resource: String,
    authorization_servers: Vec<String>,
    scopes_supported: Vec<String>,
}

#[derive(Deserialize)]
struct ServerMetadata {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
    registration_endpoint: String,
    revocation_endpoint: String,
    code_challenge_methods_supported: Vec<String>,
    token_endpoint_auth_methods_supported: Vec<String>,
    response_types_supported: Vec<String>,
    grant_types_supported: Vec<String>,
}

pub(crate) fn client() -> Result<Client> {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .https_only(true)
        .build()
        .map_err(|_| anyhow!("Could not initialize Monarch HTTPS client"))
}

pub(crate) async fn json<T: DeserializeOwned>(response: Response) -> Result<T> {
    ensure!(response.status().is_success(), "Monarch OAuth request was rejected");
    let mut response = response;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| anyhow!("Monarch response failed"))? {
        ensure!(bytes.len() + chunk.len() <= 131_072, "Monarch response exceeded size limit");
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).map_err(|_| anyhow!("Invalid Monarch OAuth response"))
}

pub(crate) async fn discover(client: &Client) -> Result<()> {
    let resource = client.get(format!("{ISSUER}/.well-known/oauth-protected-resource/mcp"))
        .send().await.map_err(|_| anyhow!("Monarch resource discovery failed"))?;
    let resource: ResourceMetadata = json(resource).await?;
    let server = client.get(format!("{ISSUER}/.well-known/oauth-authorization-server"))
        .send().await.map_err(|_| anyhow!("Monarch authorization discovery failed"))?;
    validate(&resource, &json::<ServerMetadata>(server).await?)
}

fn validate(resource: &ResourceMetadata, server: &ServerMetadata) -> Result<()> {
    ensure!(resource.resource == RESOURCE && resource.authorization_servers == [ISSUER], "Untrusted Monarch resource metadata");
    ensure!(["mcp:read", "mcp:write"].iter().all(|s| resource.scopes_supported.iter().any(|v| v == s)), "Unsupported Monarch scopes");
    // Exact comparison rejects alternate origins, credentials, ports, fragments,
    // queries and paths. Never send tokens to an endpoint taken from metadata.
    ensure!(server.issuer == ISSUER && server.authorization_endpoint == AUTHORIZE
        && server.token_endpoint == TOKEN && server.registration_endpoint == REGISTER
        && server.revocation_endpoint == REVOKE, "Untrusted Monarch authorization metadata");
    for (values, required) in [
        (&server.code_challenge_methods_supported, "S256"),
        (&server.token_endpoint_auth_methods_supported, "none"),
        (&server.response_types_supported, "code"),
        (&server.grant_types_supported, "authorization_code"),
        (&server.grant_types_supported, "refresh_token"),
    ] {
        ensure!(values.iter().any(|v| v == required), "Unsupported Monarch OAuth capabilities");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_rejects_untrusted_endpoints_and_missing_pkce() {
        let resource = ResourceMetadata { resource: RESOURCE.into(), authorization_servers: vec![ISSUER.into()], scopes_supported: vec!["mcp:read".into(), "mcp:write".into()] };
        let mut server = ServerMetadata { issuer: ISSUER.into(), authorization_endpoint: AUTHORIZE.into(), token_endpoint: TOKEN.into(), registration_endpoint: REGISTER.into(), revocation_endpoint: REVOKE.into(), code_challenge_methods_supported: vec!["S256".into()], token_endpoint_auth_methods_supported: vec!["none".into()], response_types_supported: vec!["code".into()], grant_types_supported: vec!["authorization_code".into(), "refresh_token".into()] };
        assert!(validate(&resource, &server).is_ok());
        for endpoint in ["http://api.monarch.com/oauth/token/", "https://api.monarch.com.evil.test/oauth/token/", "https://api.monarch.com/oauth/token/?next=evil", "https://user@api.monarch.com/oauth/token/"] {
            server.token_endpoint = endpoint.into();
            assert!(validate(&resource, &server).is_err());
        }
        server.token_endpoint = TOKEN.into();
        server.code_challenge_methods_supported = vec!["plain".into()];
        assert!(validate(&resource, &server).is_err());
    }
}