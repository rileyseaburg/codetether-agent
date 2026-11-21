use std::sync::Arc;

use crate::{provider::ProviderRegistry, tui::human_relay::HumanRelayProvider};

pub(super) async fn load_registry() -> Option<Arc<ProviderRegistry>> {
    super::secrets::init().await;
    let mut registry = match ProviderRegistry::shared_from_vault().await {
        Ok(shared) => (*shared).clone(),
        Err(_) => ProviderRegistry::new(),
    };
    if registry.get("human-relay").is_none() {
        registry.register(Arc::new(HumanRelayProvider::new()));
    }
    Some(Arc::new(registry))
}
