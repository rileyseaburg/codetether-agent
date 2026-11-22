use crate::config::{
    A2aConfig, AccessMode, AgentsConfig, ApprovalPolicy, LspSettings, PermissionConfig,
    PermissionProfileConfig, PolicyRequirements, ProjectTrustLevel, ProviderConfig, ReviewConfig,
    SandboxMode, SessionConfig, TelemetryConfig, UiConfig,
};
use serde::{Deserialize, Serialize};

/// Main configuration structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub default_provider: Option<String>,
    #[serde(default)]
    pub default_model: Option<String>,
    #[serde(default)]
    pub access_mode: Option<AccessMode>,
    #[serde(default)]
    pub sandbox_mode: Option<SandboxMode>,
    #[serde(default)]
    pub approval_policy: Option<ApprovalPolicy>,
    #[serde(default)]
    pub trust_level: Option<ProjectTrustLevel>,
    #[serde(default)]
    pub permission_profile: Option<PermissionProfileConfig>,
    #[serde(default)]
    pub requirements: PolicyRequirements,
    #[serde(default)]
    pub providers: std::collections::HashMap<String, ProviderConfig>,
    /// Persistent global and trusted-project MCP subprocess definitions.
    #[serde(default)]
    pub mcp: super::McpConfig,
    #[serde(default)]
    pub agents: AgentsConfig,
    #[serde(default)]
    pub permissions: PermissionConfig,
    #[serde(default)]
    pub a2a: A2aConfig,
    #[serde(default)]
    pub ui: UiConfig,
    #[serde(default)]
    pub session: SessionConfig,
    #[serde(default)]
    pub telemetry: TelemetryConfig,
    #[serde(default)]
    pub guardrails: super::guardrails::CostGuardrails,
    #[serde(default)]
    pub lsp: LspSettings,
    #[serde(default)]
    pub rlm: codetether_rlm::RlmConfig,
    #[serde(default)]
    pub review: ReviewConfig,
}
