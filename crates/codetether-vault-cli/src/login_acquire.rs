//! Acquire credentials without mutating the existing profile on failure.
use crate::args::Login;
use codetether_secrets::login::SavedSpiffe;

pub(super) async fn run(
    address: &str,
    method: Login,
) -> anyhow::Result<(String, Option<SavedSpiffe>)> {
    let token = match method {
        Login::Token { stdin } => {
            tokio::task::spawn_blocking(move || crate::token_input::read(stdin)).await??
        }
        Login::Oidc {
            mount,
            role,
            no_browser,
        } => crate::oidc::login(address, &mount, &role, no_browser).await?,
        Login::Device(args) => crate::device::login(address, &args).await?,
        Login::Spiffe(args) => {
            let (token, settings) = crate::spiffe::login(address, &args).await?;
            return Ok((token, Some(settings)));
        }
    };
    Ok((token, None))
}
