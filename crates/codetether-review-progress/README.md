# Review progress

Bounded, **non-authoritative** task-review telemetry. The parent runtime remains responsible for durable task/review state, permissions, fencing, and adapter wiring. This crate performs no filesystem or network I/O.

## API

- `ProgressHub::new(max_reviews, event_capacity)` creates a cloneable in-memory hub. Limits are 1–4096 retained reviews and 1–65536 requested broadcast slots (Tokio rounds event capacity to a power of two).
- `admit(review_id, task_id)` retains and publishes `Admitted`, sequence 1. Duplicate IDs or full capacity return typed errors; no review is silently evicted.
- `publish(&id, Update { stage, tool, counts })` advances the per-review sequence and records a stage transition. All publication, including broadcast send, is serialized under one short mutex. It does not wait for receivers. This is not a full authoritative lifecycle validator; only terminal immutability is enforced.
- `heartbeat(&id)` publishes liveness without resetting the current stage or counters. `start_heartbeats(period)` installs the single automatic driver for a hub. Period must be positive and at most 5 seconds. Retain the returned guard; dropping it stops the driver. A running Tokio runtime with time enabled is required. Executor stalls can delay scheduling; this is a cadence guarantee under a healthy executor, not a hard real-time guarantee.
- `subscribe()` returns a Tokio broadcast receiver. Slow consumers get `Lagged`; disconnected consumers can reconnect. **Subscribe before querying `latest`**, then ignore events whose sequence is at or below that snapshot. This avoids a query/subscribe gap.
- `latest(&id)` clones the most recent event, including a retained terminal event. Missing means never admitted or explicitly released, not "done".
- `timings(&id)` returns eight fixed-name cumulative timing buckets with no ID/model/task labels. Durations are exclusive stage dwell at the last publication, not sums of overlapping tool spans. Heartbeats keep a quiet active review's summary fresh.
- `release(&id)` is accepted only for a terminal review. The caller must first arrange authoritative-store handoff and ensure no consumer still relies on hub lookup. Owned event clones remain usable. Released IDs must not be reused for later attempts.

## Wire and privacy contract

`ReviewStage`, `ProgressEvent`, `Update`, `ToolKind`, `Counts`, `Timings`, and `Id` support serde. Unknown object fields and unknown enum variants are rejected. Updates contain no output/reasoning/error-string field, arbitrary tool-name field, model string, or credential field. `ToolKind` has only `Read`, `Search`, `Test`, `Inspect`, and `Other` variants; unknown runtime tool names map to `Other` in the parent adapter.

Identifiers are bounded to 1–128 ASCII letters/digits/hyphens/underscores and validated on deserialization. They are identifiers, not a channel for arbitrary text or secrets; the adapter must never place credentials or encoded tool output in them. This crate is a typed telemetry boundary, not a classifier that can recognize secrets disguised as legitimate IDs.

Event timestamps use a wall-clock anchor at admission plus monotonic Tokio elapsed time. Wall-clock corrections therefore cannot make emitted timestamps go backwards. Explicit updates (even repeated stages) start a new stage interval. Heartbeats do not. Total sequence/timestamp counters never wrap; sequence exhaustion returns an error, while duration sums saturate.

Terminal stages are `Passed`, `Failed`, `Unavailable`, `Cancelled`, and `Stale`. They reject all later updates and heartbeats. The hub is deliberately allowed to fill with terminals rather than evict unreleased results. Process restart loses this telemetry; consumers must use the authoritative store for durable recovery.

## Timing mapping

| Stage | Exclusive timing bucket |
| --- | --- |
| Admitted | admission_ms |
| Queued | queue_ms |
| Snapshot | snapshot_ms |
| ProviderResolution | provider_ms |
| ReviewStarted, RequirementStarted, ToolFinished | model_ms |
| ToolStarted | tool_ms |
| RequirementResult | receipt_ms |
| Finalizing | finalize_ms |
| Terminal | none; elapsed freezes |

## Integration and tests

The parent adds this crate to workspace members and dependencies, then runs:

```sh
cargo test -p codetether-review-progress
```

The child used a temporary crate-local `[workspace]` stanza for isolated `cargo test --manifest-path crates/codetether-review-progress/Cargo.toml`; it is intentionally not part of the delivered manifest. No root manifest/runtime files are included in the commit. See `VALIDATION.md` for observed evidence and limits.
