//! Actual independent execution observations, not model-authored approval claims.
use crate::{CommandObservation, ProofLevel};
use serde::{Deserialize, Serialize};

/// Whether recorded execution may be reused when all other inputs match.
/// # Examples
/// Use `FreshOnly` for time-, randomness-, order- or external-state-sensitive work.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reproducibility {
    /// Runtime policy declares the complete input set deterministic.
    Deterministic,
    /// Every applicability decision requires a fresh independent execution.
    FreshOnly,
}

/// Version of the signed observation contract; unknown versions fail decoding.
/// # Examples
/// `ObservationVersion::V1` cannot be inferred from a legacy report artifact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObservationVersion {
    /// Original structured execution observation schema.
    #[serde(rename = "review-observation-v1")]
    V1,
}

/// Host-recorded evidence accompanying one independently signed receipt.
/// # Examples
/// Construct from actual execution records; never deserialize worker text and sign it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionObservation {
    /// Explicit structured contract, separate from an unstructured report.
    pub version: ObservationVersion,
    /// Original requirement's proof category, supplied by trusted task mapping.
    pub required_level: ProofLevel,
    /// Actual category observed; never promoted by a reuse policy.
    pub observed_level: ProofLevel,
    /// Independent execution identity from the runtime, not verifier prose.
    pub execution_id: String,
    /// Conservative execution dependency declaration from runtime policy.
    pub reproducibility: Reproducibility,
    /// Nonempty, ordered actual invocations with retained output identities.
    pub commands: Vec<CommandObservation>,
}
