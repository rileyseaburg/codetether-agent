//! Configuration and Vault construction with application-supplied providers.
use super::*;
impl ProviderRegistry {
    /// Initialize providers from configuration and permitted fallbacks.
    /// # Arguments
    /// * `config` — Application configuration for provider initialization.
    /// # Returns
    /// An instrumented registry populated under the shared fallback policy.
    /// # Errors
    /// Returns the first configured provider constructor failure.
    /// # Examples
    /// ```no_run
    /// # async fn load<H: codetether_provider_factory::Host>(config: &codetether_config::Config) -> anyhow::Result<()> {
    /// let _registry = codetether_provider_registry::ProviderRegistry::from_config::<H>(config).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn from_config<H: codetether_provider_factory::Host>(
        config: &codetether_config::Config,
    ) -> Result<Self> {
        let mut registry = Self::new();
        codetether_provider_factory::config::populate_from_config::<H>(&mut registry, config)
            .await?;
        Ok(registry)
    }
    /// Initialize providers from Vault and permitted fallbacks.
    /// # Returns
    /// An instrumented registry populated from Vault and permitted fallbacks.
    /// # Errors
    /// Returns Vault provider discovery failures.
    /// # Examples
    /// ```no_run
    /// # async fn load<H: codetether_provider_factory::Host>() -> anyhow::Result<()> {
    /// let _registry = codetether_provider_registry::ProviderRegistry::from_vault::<H>().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn from_vault<H: codetether_provider_factory::Host>() -> Result<Self> {
        let mut registry = Self::new();
        codetether_provider_factory::vault::populate_from_vault::<H>(&mut registry).await?;
        Ok(registry)
    }

    /// Initialize only the provider named by `model_str` from Vault and permitted fallbacks.
    ///
    /// Returns `Ok(None)` when `model_str` has no provider prefix or the targeted
    /// provider could not be resolved, signaling callers to fall back to [`Self::from_vault`].
    ///
    /// # Arguments
    /// * `model_str` — Provider-qualified model string (e.g. `"unsloth/qwen4"`).
    ///
    /// # Returns
    /// `Some(registry)` when the targeted provider resolved `model_str`, or `None`.
    ///
    /// # Errors
    /// Returns Vault authentication or secret-read failures.
    ///
    /// # Examples
    /// ```no_run
    /// # async fn load<H: codetether_provider_factory::Host>() -> anyhow::Result<()> {
    /// let _registry = codetether_provider_registry::ProviderRegistry::from_vault_for_model::<H>(
    ///     "unsloth/qwen4",
    /// )
    /// .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn from_vault_for_model<H: codetether_provider_factory::Host>(
        model_str: &str,
    ) -> Result<Option<Self>> {
        let (Some(provider_name), _) =
            codetether_provider_core::routing::parse_model_string(model_str)
        else {
            return Ok(None);
        };
        let mut registry = Self::new();
        if !codetether_provider_factory::vault::populate_single_from_vault::<H>(
            &mut registry,
            provider_name,
        )
        .await?
        {
            return Ok(None);
        }
        if registry.resolve_model(model_str).is_ok() {
            Ok(Some(registry))
        } else {
            Ok(None)
        }
    }
}
