//! Private inherited control transport; ordinary stdin requests stay unchanged.
use anyhow::{Result, ensure};
use std::{future::Future, io::Read};
#[cfg(unix)]
#[path = "parent_driver.rs"]
mod driver;
#[cfg(unix)]
#[path = "parent_open.rs"]
mod open;
#[cfg(unix)]
type Channel = tokio::net::UnixStream;
#[cfg(not(unix))]
pub(super) struct Channel;

pub(super) fn input() -> Result<(Vec<u8>, Option<Channel>)> {
    let mut args = std::env::args_os().skip(1);
    if let Some(mode) = args.next() {
        ensure!(
            mode == "--parent-control-v1" && args.next().is_none(),
            "REVIEW_HELPER_ARGUMENT_INVALID"
        );
        #[cfg(unix)]
        {
            return open::input().map(|(bytes, channel)| (bytes, Some(channel)));
        }
        #[cfg(not(unix))]
        anyhow::bail!("REVIEW_PARENT_TRANSPORT_UNSUPPORTED");
    }
    let mut bytes = Vec::new();
    std::io::stdin().take(1_048_577).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= 1_048_576, "review input too large");
    Ok((bytes, None))
}

pub(super) async fn run<T>(channel: Option<Channel>, review: impl Future<Output = T>) -> Result<T> {
    let Some(channel) = channel else {
        return Ok(review.await);
    };
    #[cfg(unix)]
    {
        driver::run(channel, review).await
    }
    #[cfg(not(unix))]
    {
        let _ = channel;
        anyhow::bail!("REVIEW_PARENT_TRANSPORT_UNSUPPORTED")
    }
}

// Neither an environment variable nor model JSON may select an authority.
// The service supplies this mode together with its private duplex descriptor.
