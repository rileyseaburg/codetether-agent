//! Vault initialization and reuse of the application's process-wide cache.
use super::*;
impl<H: Application> ProviderRegistry<H> {
    /// Load providers using the existing Vault and fallback policy.
    /// # Errors
    /// Propagates Vault provider discovery failures.
    /// # Arguments
    /// The application binding is selected by `H`.
    /// # Returns
    /// A registry populated from Vault and permitted fallbacks.
    /// # Examples
    /// ```no_run
    /// # async fn example<H: codetether_application_providers::Application>() -> anyhow::Result<()> {
    /// let _registry = codetether_application_providers::ProviderRegistry::<H>::from_vault().await?;
    /// # Ok(()) }
    /// ```
    pub async fn from_vault() -> Result<Self> {
        Ok(Self::from(
            codetether_provider_registry::ProviderRegistry::from_vault::<H::Factory>().await?,
        ))
    }
    /// Load the registry once and reuse the application's cache for subsequent calls.
    /// Failed initialization leaves the cache empty so a later call can retry.
    /// Unconfigured fallback-only loads are not cached, allowing later login.
    /// # Errors
    /// Propagates the underlying initialization error.
    /// # Arguments
    /// The application supplies a process-wide cache cell.
    /// # Returns
    /// The shared cached registry, initialized once after a successful load.
    /// # Examples
    /// ```no_run
    /// # async fn example<H: codetether_application_providers::Application>() -> anyhow::Result<()> {
    /// let _registry = codetether_application_providers::ProviderRegistry::<H>::shared_from_vault().await?;
    /// # Ok(()) }
    /// ```
    pub async fn shared_from_vault() -> Result<Arc<Self>> {
        if let Some(registry) = H::cache().get() {
            return Ok(registry.clone());
        }
        if codetether_secrets::ensure_secrets_manager()
            .await?
            .is_none()
        {
            return Self::from_vault().await.map(Arc::new);
        }
        H::cache()
            .get_or_try_init(|| async { Self::from_vault().await.map(Arc::new) })
            .await
            .cloned()
    }

    /// Load only the provider required by `model` when the process-wide cache is
    /// still cold, avoiding full Vault provider enumeration on single-model runs.
    ///
    /// Reuses the cached full registry immediately when already populated, does
    /// not populate the global cache with a partial registry, and falls back to
    /// [`Self::shared_from_vault`] when `model` is omitted, unqualified, or not
    /// resolved by the targeted lookup.
    ///
    /// # Arguments
    /// * `model` — Optional `"provider/model"` string selected for the run.
    ///
    /// # Returns
    /// A registry able to serve `model` (targeted or full shared registry).
    ///
    /// # Errors
    /// Propagates Vault authentication or provider initialization failures.
    ///
    /// # Examples
    /// ```no_run
    /// # async fn example<H: codetether_application_providers::Application>() -> anyhow::Result<()> {
    /// let _registry = codetether_application_providers::ProviderRegistry::<H>::shared_from_vault_for_model(
    ///     Some("unsloth/qwen4"),
    /// )
    /// .await?;
    /// # Ok(()) }
    /// ```
    pub async fn shared_from_vault_for_model(model: Option<&str>) -> Result<Arc<Self>> {
        if let Some(registry) = H::cache().get() {
            return Ok(registry.clone());
        }
        if let Some(model_str) = model
            && let Some(registry) =
                codetether_provider_registry::ProviderRegistry::from_vault_for_model::<H::Factory>(
                    model_str,
                )
                .await?
        {
            return Ok(Arc::new(Self::from(registry)));
        }
        Self::shared_from_vault().await
    }
}
