use super::*;
impl Fixture {
    pub fn new(knowledge: DependencyKnowledge) -> Self {
        let source = tempfile::tempdir().unwrap();
        std::fs::write(source.path().join("code"), "one").unwrap();
        let manifest = Manifest::capture(source.path(), &["code".into()], knowledge).unwrap();
        let binding =
            Fingerprint::new(Digest::of(b"original"), &manifest, "env", "rust", "p1").unwrap();
        let output = tempfile::tempdir().unwrap();
        let store = ArtifactStore::open(output.path()).unwrap();
        let report = store.put(b"report").unwrap();
        let signer = SigningAuthority::from_seed(
            Issuer {
                authority: "reviewer".into(),
                trust_domain: "test".into(),
            },
            &[1; 32],
        )
        .unwrap();
        Self {
            source,
            output,
            manifest,
            binding,
            store,
            signer,
            report,
        }
    }
}
