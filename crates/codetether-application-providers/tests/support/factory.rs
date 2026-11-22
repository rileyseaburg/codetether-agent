//! Unexpected native construction fails without contacting any real provider.
use codetether_bedrock_auth::AwsCredentials;
use codetether_provider_core::Provider;
use std::sync::Arc;
type Built = anyhow::Result<Arc<dyn Provider>>;
pub struct Factory;
impl codetether_provider_factory::Host for Factory {
    async fn ensure_bedrock_fresh() {}
    fn bedrock_with_credentials(_: AwsCredentials, _: String) -> Built {
        unreachable!()
    }
    fn bedrock_with_region(_: String, _: String) -> Built {
        unreachable!()
    }
    fn local_cuda_new(_: String) -> Built {
        unreachable!()
    }
    fn local_cuda_with_paths(_: String, _: String, _: Option<String>, _: Option<String>) -> Built {
        unreachable!()
    }
    fn copilot_new(_: String) -> Built {
        unreachable!()
    }
    fn copilot_with_base_url(_: String, _: String, _: &str) -> Built {
        unreachable!()
    }
    fn copilot_enterprise(_: String, _: String) -> Built {
        unreachable!()
    }
}
