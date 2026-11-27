//! Independent runtime publication; never an interface for signing worker prose.
use crate::{
    ArtifactStore, Digest, ExecutionObservation, ReceiptBundle, ReceiptClaims, Result,
    SigningAuthority,
};
impl ReceiptBundle {
    /// Retain actual observations and sign their complete output/reference set.
    /// # Arguments
    /// `authority` is controlled by the independent runtime. `claims` and
    /// `observation` must come from that execution, never unchecked model text.
    /// `store` is owner-authorized immutable evidence storage.
    /// # Returns
    /// The immutable bundle's content address; this is not task completion.
    /// # Errors
    /// Rejects inconsistent records, missing/corrupt outputs and publication errors.
    /// Failed publication never overwrites existing or contrary evidence.
    /// # Examples
    /// Call `ReceiptBundle::issue(&authority, &store, claims, observation)?`
    /// only after the independent runtime has recorded the actual invocations.
    pub fn issue(
        authority: &SigningAuthority,
        store: &ArtifactStore,
        mut claims: ReceiptClaims,
        observation: ExecutionObservation,
    ) -> Result<Digest> {
        observation.check(&claims)?;
        for id in observation.output_ids() {
            store.verify(id)?;
            if !claims.artifacts.contains(&id) {
                claims.artifacts.push(id);
            }
        }
        let observation_id = store.put(&serde_json::to_vec(&observation)?)?;
        if !claims.artifacts.contains(&observation_id) {
            claims.artifacts.push(observation_id);
        }
        for id in &claims.artifacts {
            store.verify(*id)?;
        }
        let receipt = authority.issue(claims)?;
        let bundle = Self::new(receipt, observation_id);
        store.put(&serde_json::to_vec(&bundle)?)
    }
}
