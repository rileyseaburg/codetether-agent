//! Isolated factory/cache bindings and local Vault fixture.
mod factory;
mod fixture;
pub mod scenario;
use codetether_application_providers::{Application, ProviderRegistry};
use std::sync::Arc;
use tokio::sync::OnceCell;
pub struct App;
impl Application for App {
    type Factory = factory::Factory;
    fn cache() -> &'static OnceCell<Arc<ProviderRegistry<Self>>> {
        static CACHE: OnceCell<Arc<ProviderRegistry<App>>> = OnceCell::const_new();
        &CACHE
    }
}
