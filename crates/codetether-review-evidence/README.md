# Review evidence primitives

Standalone evidence manifests, immutable-by-API artifacts, Ed25519 receipts and
fail-closed reuse decisions. This crate does not implement a coordinator, mark
tasks done, launch reviews, discover dependencies, or read environment secrets.

## Complete example

```rust
use codetether_review_evidence::*;
let root = tempfile::tempdir()?;
std::fs::write(root.path().join("source.rs"), "reviewed bytes")?;
let manifest = Manifest::capture(root.path(), &["source.rs".into()], DependencyKnowledge::Complete)?;
let text = Digest::of(b"original requirement");
let binding = Fingerprint::new(text, &manifest, "environment-v1", "rust-1.85", "policy-v1")?;
let artifacts = tempfile::tempdir()?;
let store = ArtifactStore::open(artifacts.path())?;
let report = store.put(b"independently observed result")?;
// Demonstration seed only. Keep actual signing keys outside the worker's authority.
let signer = SigningAuthority::from_seed(Issuer {
    authority: "independent-reviewer".into(), trust_domain: "example".into(),
}, &[7; 32])?;
let receipt = signer.issue(ReceiptClaims {
    requirement_id: "FR09".into(), required_text_digest: text,
    binding: binding.clone(), namespace: "tenant/session".into(),
    execution_id: "review-execution-1".into(), issued_at: 100, expires_at: 200,
    verdict: Verdict::Pass, proof_level: ProofLevel::FocusedCiLike, artifacts: vec![report],
})?;
let expected = ReuseRequest {
    requirement_id: "FR09", required_text_digest: text, binding: &binding,
    manifest: &manifest, namespace: "tenant/session", execution_id: "review-execution-1",
    required_level: ProofLevel::FocusedCiLike, now: 150,
};
assert!(matches!(validate_reuse(&receipt, &expected, &signer.trust_anchor(), &store,
    &ReusePolicy::default()), ReuseDecision::Reusable { observed_level: ProofLevel::FocusedCiLike }));
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Trust and integration contract

- `Manifest::capture` hashes explicitly selected file bytes whether Git-tracked,
  dirty or untracked. It normalizes `.`/duplicate selections, rejects `..`, and
  uses capability-relative opens to prevent symlink escapes. In-root symlinks
  bind both their selected name and resolved target. Select files, not directories.
- `DependencyKnowledge::Complete` must come from independent dependency analysis.
  It is not proof that a worker selected every input. Dynamic/unknown dependencies
  require `Unknown` and always force fresh review. Include lockfiles, instructions,
  command/test definitions, fixtures and relevant configuration in the closure.
- `Fingerprint` includes original text, manifest and explicit nonsecret environment,
  toolchain and policy identities. Include relevant command/options/platform changes
  in these identities or selected files; there is no ambient environment harvesting.
- `SigningAuthority` signs independently observed claims. Its key must not be
  accessible to the worker. Issuance validates structure, not the truth of a test.
  A worker-supplied boolean, claimed issuer name, or self-signed receipt grants nothing.
  `TrustAnchor` and `ReuseRequest` must be populated from trusted coordinator state,
  never copied blindly out of the receipt under test.
- `execution_id` is the expected original verification execution, not the new
  worker retry's identity. Reuse rechecks namespace, execution, requirement,
  binding, signature, current files, finite validity window and artifact bytes.
- Proof levels deliberately have no ordinal comparison. Default reuse requires
  exact equality. Explicit `(required, observed)` substitutions preserve and return
  the actual observed category; they do not turn mock evidence into live evidence.
- Failed/partial receipts cannot be reused. Future-dated and expired receipts fail.
  Live deployment and platform evidence require an explicit maximum-age policy;
  even that policy cannot extend expiry or excuse dependency/authority mismatches.
- Artifacts publish by no-clobber hard-link inside the opened directory after data
  sync, then verify the published content and sync the directory. Corrupt existing
  objects are rejected, not silently overwritten. Crash leftovers may include
  `.pending-*` files; garbage collection and retention are coordinator concerns.
- Directory capabilities prevent namespace escapes, not local administration or
  writable-file tampering. Reads always verify hashes. Use a protected store when
  an adversarial worker must not mutate authoritative records.
- Manifest reads are not a transaction across a mutable tree. Review immutable
  snapshots and fence coordinator finalization against later workspace changes.
  The reuse result proves applicability of evidence, not overall task completion.

## Focused validation

```sh
cargo test -p codetether-review-evidence
cargo clippy -p codetether-review-evidence --all-targets --no-deps -- -D warnings
cargo fmt -p codetether-review-evidence -- --check
```
