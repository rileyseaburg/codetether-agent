use super::*;
impl Fixture {
    pub fn claims(&self, proof_level: ProofLevel) -> ReceiptClaims {
        ReceiptClaims {
            requirement_id: "FR09".into(),
            required_text_digest: self.binding.requirement,
            binding: self.binding.clone(),
            namespace: "tenant/session".into(),
            execution_id: "execution-1".into(),
            issued_at: 10,
            expires_at: 20,
            verdict: Verdict::Pass,
            proof_level,
            artifacts: vec![self.report],
        }
    }
    pub fn receipt(&self, level: ProofLevel) -> Receipt {
        self.signer.issue(self.claims(level)).unwrap()
    }
}
