# Validation evidence

Validation level: **focused CI-like**, with in-process/paused-time fixtures; no live runtime integration claimed.

## Tests-first sequence

The crate's integration tests were written before the public API implementation. The initial command:

```sh
cargo test --manifest-path crates/codetether-review-progress/Cargo.toml --test order
```

exited 101 because `Id`, `ProgressHub`, `ReviewStage`, and `Update` did not exist yet. This was an **API compilation red**, not a claimed runtime assertion failure. After implementation, the first suite run exited 0 with 7 integration tests and 16 doc tests. Additional heartbeat/terminal/capacity boundary tests were then added.

## Final focused run

```sh
CARGO_TARGET_DIR="$PWD/crates/codetether-review-progress/target" \
  cargo test --manifest-path crates/codetether-review-progress/Cargo.toml --offline
```

Observed exit 0: **11 integration tests and 16 doc tests**, no ignored tests. Coverage includes concurrent publication order; 10,000 updates with a lagged subscriber; reconnect/latest recovery; explicit terminal release/full registry refusal; every terminal variant; bounded capacities; serde unknown-field and invalid-tool rejection; bounded identifier validation; all eight exclusive timing buckets; <=5-second heartbeat cadence with paused time; missed-tick coalescing; driver/hub drop and absent-runtime behavior.

A preceding test invocation was waiting for the build-directory lock held by an automatic LSP workspace check. Only that waiting Cargo test process was interrupted (exit 130). The final command used a separate child-local target directory; unrelated checks were not interrupted. These were the only relevant command failures after the initial API red.

A temporary crate-local `[workspace]` stanza isolated these tests from the unregistered parent workspace. It is removed from the delivered manifest; source and tests are unchanged. The parent must register the package before running `cargo test -p codetether-review-progress`. The temporary local Cargo.lock and target outputs remain ignored on disk rather than being deleted.

## Static/local checks and scope

- `cargo fmt --manifest-path crates/codetether-review-progress/Cargo.toml` used before the final test run.
- Native line-count scan: each crate Rust file is at most 50 nonblank, non-comment lines.
- Child `git diff --exit-code -- Cargo.toml Cargo.lock`: no root changes.
- No existing runtime source files changed. No explicit broad build/check or Python execution. Clippy was not run because this task restricts validation to focused Cargo tests.
- Root workspace registration, durable task-store behavior, parent adapter integration, live metrics export, and real runtime scheduling under load are **not-run** and remain parent responsibilities.
