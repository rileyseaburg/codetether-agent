//! Resolve saved declarations without inheriting unrelated CLI environment defaults.
use crate::{args::Login, device_args::DeviceArgs, spiffe_args::SpiffeLoginArgs};
use codetether_secrets::{login::IdentityAuth, spiffe::SpiffeSource};

pub(crate) async fn run(no_browser: bool) -> anyhow::Result<()> {
    let config = crate::identity::current()?;
    config.validate()?;
    crate::login::run(method(config.auth, no_browser)).await
}

pub(crate) fn method(auth: IdentityAuth, no_browser: bool) -> Login {
    match auth {
        IdentityAuth::Oidc { mount, role } => Login::Oidc {
            mount,
            role,
            no_browser,
        },
        IdentityAuth::Device {
            issuer,
            client_id,
            mount,
            role,
        } => Login::Device(DeviceArgs {
            issuer,
            client_id,
            mount,
            role,
            no_browser,
        }),
        IdentityAuth::Spiffe { settings } => {
            let (socket, svid_file) = match settings.source {
                SpiffeSource::Socket(path) => (Some(path.to_string_lossy().into_owned()), None),
                SpiffeSource::SvidFile(path) => (None, Some(path)),
            };
            Login::Spiffe(SpiffeLoginArgs {
                role: Some(settings.role),
                mount: settings.mount,
                audience: settings.audience,
                socket,
                svid_file,
                trust_domain: Some(settings.trust_domain),
                spiffe_id: Some(settings.spiffe_id),
            })
        }
    }
}

pub(crate) fn declaration(method: &Login) -> Option<IdentityAuth> {
    match method {
        Login::Oidc { mount, role, .. } => Some(IdentityAuth::Oidc {
            mount: mount.clone(),
            role: role.clone(),
        }),
        Login::Device(args) => Some(IdentityAuth::Device {
            issuer: args.issuer.clone(),
            client_id: args.client_id.clone(),
            mount: args.mount.clone(),
            role: args.role.clone(),
        }),
        // SPIFFE is populated from the verified result, not unchecked inputs.
        Login::Token { .. } | Login::Spiffe(_) => None,
    }
}
