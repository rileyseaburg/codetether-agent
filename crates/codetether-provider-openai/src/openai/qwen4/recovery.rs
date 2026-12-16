//! Give the existing stream restart loop time for a local llama-server cold start.

use super::OpenAIProvider;
use std::io::{self, ErrorKind};
use std::net::IpAddr;

impl OpenAIProvider {
    fn is_loopback_qwen4(&self) -> bool {
        self.is_qwen4()
            && reqwest::Url::parse(&self.api_base).is_ok_and(|url| {
                url.host_str().is_some_and(|host| {
                    matches!(host, "localhost" | "[::1]")
                        || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
                })
            })
    }

    // RestartPolicy reads "Try again in" hints. Allow for the service manager's
    // 10s restart delay without losing the original connection error.
    pub(in crate::openai) fn qwen4_restart_hint(&self, error: anyhow::Error) -> anyhow::Error {
        if self.is_loopback_qwen4()
            && error.chain().any(|cause| {
                cause
                    .downcast_ref::<io::Error>()
                    .is_some_and(|err| err.kind() == ErrorKind::ConnectionRefused)
            })
        {
            error.context(
                "Local Qwen4 connection refused. Check llama-server and available memory. Try again in 15s.",
            )
        } else {
            error
        }
    }

    // Cold loads can exceed two minutes, with some retries already spent
    // before llama-server binds its socket.
    pub(in crate::openai) fn qwen4_loading_hint(
        &self,
        status: reqwest::StatusCode,
        text: &str,
    ) -> &'static str {
        if status == reqwest::StatusCode::SERVICE_UNAVAILABLE
            && self.is_loopback_qwen4()
            && serde_json::from_str::<serde_json::Value>(text)
                .is_ok_and(|body| body["error"]["message"] == "Loading model")
        {
            " Local Qwen4 is loading. Try again in 45s."
        } else {
            ""
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codetether_provider_core::retry::timing::from_message;

    #[test]
    fn qwen4_only_retries_cold_starts_on_loopback() {
        for (provider, host, local) in [
            ("qwen4", "127.0.0.1", true),
            ("local-qwen4", "localhost", true),
            ("qwen4_local", "[::1]", true),
            ("qwen4", "localhost.example.org", false),
            ("qwen4", "192.0.2.1", false),
            ("cerebras", "127.0.0.1", false),
        ] {
            let client = OpenAIProvider::with_base_url_optional_key(
                None,
                format!("http://{host}:58090/v1"),
                provider,
            )
            .unwrap();
            for (kind, expected) in [
                (ErrorKind::ConnectionReset, false),
                (ErrorKind::ConnectionRefused, local),
            ] {
                let error = client.qwen4_restart_hint(io::Error::from(kind).into());
                assert_eq!(from_message(&error.to_string()).is_some(), expected);
            }
        }
    }
}
