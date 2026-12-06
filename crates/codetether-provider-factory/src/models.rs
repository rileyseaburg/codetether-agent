//! Model-provider dispatch that does not require an API key.
use codetether_provider_core::Provider;
use codetether_secrets::ProviderSecrets;
use std::sync::Arc;
pub(super) fn dispatch<H: crate::Host>(
    id: &str,
    secrets: &ProviderSecrets,
) -> Option<Option<Arc<dyn Provider>>> {
    Some(match id {
        "bonsai" => crate::bonsai::vault(secrets),
        "local-cuda" | "local_cuda" | "localcuda" => {
            crate::special::dispatch_local_cuda::<H>(secrets)
        }
        "huggingface" => crate::special::dispatch_huggingface(secrets),
        "qwen4" | "qwen4-local" | "qwen4_local" | "local-qwen4" | "local_qwen4" => {
            crate::qwen4::dispatch(secrets)
        }
        _ => return None,
    })
}
