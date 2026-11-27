# ADR: Durable, observable task-completion verification

- **Status:** Proposed — not an approved or implemented runtime change.
- **Date:** 2026-11-25
- **Decision scope:** `session_task` completion latency, review execution, and evidence reuse.
- **Implementation specification:** [TRD: Task verification lifecycle](trd-task-verification-lifecycle.md).
- **Source-change tracking:** [Partial implementation and validation limits](task-verification-progress-status.md); this is not delivery or deployment evidence.
- **Authority:** The user requested an ADR and a separate TRD after investigation of slow task operations. This document does not authorize implementation, deployment, spending changes, or weakening verification.

## 1. Context and evidence

The expensive operation is not ordinary task bookkeeping. A request to mark a task `done` synchronously launches an independent agent, waits for its tools and verdict, and only then updates the task.

**Static/local evidence:** [diagnosis](../../artifacts/session-task-latency/diagnosis.md) and [reproducible read-only query](../../artifacts/session-task-latency/timings.sql), from canonical session `fedb9fd1-dc53-4802-879e-5faf04d1fc6d`:

| Operation | Observed call-to-result persistence gap |
| --- | --- |
| `list` | 0.024–1.094 seconds, five calls |
| `task_add` | 0.053 seconds, one call |
| `task_status: in_progress` | 0.051–0.417 seconds, three calls |
| `task_status: done` | 180.586, 136.365, and 161.538 seconds |

These are persistence-timestamp gaps, not tool-internal CPU timings or production latency percentiles. They include scheduling and persistence overhead; the sample is small. The task journal contained five events / 6,407 bytes. Protected task-store routing was absent on that machine. No evidence establishes storage throughput as the dominant cause of those three slow completions.

### Baseline implementation observed during diagnosis

The following describes the diagnostic baseline, before the partial source edits
tracked above. It is not a statement that the current working tree still lacks
every proposed component.

1. [`handlers/task_review.rs`](../../crates/codetether-session-task/src/handlers/task_review.rs) awaits verification before allowing `done`; non-completion updates avoid the verifier.
2. [`task_review.rs`](../../crates/codetether-native-goal-tools/src/task_review.rs) creates a new review request containing the saved task and evidence on each attempt. It does not carry reusable accepted findings.
3. The [verifier charter](../../crates/codetether-goal-verification/src/verify_charter.md) requires independently checking every claim. Repeated attempts therefore repeat code, test, and provenance checks.
4. The [native execution configuration](../../crates/codetether-goal-verification/src/runtime/execute.rs) supplies 40 steps and 600 seconds. [Loop composition](../../crates/codetether-goal-verification/src/runtime/application/execute.rs) passes no nested progress-event channel or bus.
5. The [protected service](../../crates/codetether-task-store-service/src/server.rs) serializes connections; its [connection handler](../../crates/codetether-task-store-service/src/server_connection.rs) holds the store mutex during validation/review. This creates a separate head-of-line-blocking risk, but was not the measured local cause.
6. Limits differ by execution path: the protected [review subprocess](../../crates/codetether-task-store-service/src/review_spawn.rs) has a 120-second outer timeout, and the [client transport](../../crates/codetether-task-store-client/src/transport.rs) has a 150-second read timeout. The native 600-second budget is not an effective protected-service allowance today.

## 2. Decision drivers

- Keep the invariant: only independent verification can establish `done`.
- Make admission and ordinary reads responsive even when model/provider work is slow.
- Make review state, activity, queueing, cancellation, and cost visible.
- Avoid redoing unchanged verification without trusting worker-authored assertions.
- Preserve original requirements, evidence levels, human controls, and append-only audit history.
- Preserve the distinction between local journals and service-protected authority described in [protected task storage](../protected-task-store.md).
- Recover safely from timeouts, retries, disconnects, concurrent edits, and process restarts.

## 3. Decision

### 3.1 Separate submission, review, and completion

Introduce a shared `ReviewCoordinator` contract with durable review IDs and an asynchronous lifecycle. A capable client submits a completion request and receives an acknowledgment **after durable admission**, without waiting for a model. An acknowledgment means `accepted`, not `verified_done`.

Keep task status and review state separate. A task remains in its existing nonterminal status while its review is `queued`, `running`, or `finalizing`. Review outcomes are `passed`, `failed`, `unavailable`, `cancelled`, or `stale`. Only a successful fenced finalization atomically records `passed` and changes the task to `done`.

The existing `task_status` request with `status: done` becomes an admission request only for clients that negotiate the new contract. Legacy clients retain synchronous completion semantics through an adapter outside store locks; they must never mistake admission for completion. New runtime instructions and terminal-response gates must understand pending verification before asynchronous admission is enabled.

### 3.2 Make one owner responsible for review jobs

The native runtime owns local jobs; the protected service owns protected jobs. Both implement the same state machine, but do not share trust assumptions. A local registry is not a security boundary against a full-access agent. In protected mode, only the service can persist authoritative review outcomes or final task status; a client-supplied receipt or `accepted: true` has no authority.

Persist the lifecycle in the authoritative append-only task journal using versioned events. Use one compound finalization event for the successful review and task transition, avoiding a dual-write between a review database and task JSONL. Indexes and in-memory queues are rebuildable projections. Large reports are immutable, hash-addressed artifacts in the corresponding authority's storage, durably published before a journal event references them.

### 3.3 Run slow work outside critical sections

Snapshot the saved task, relevant revisions, evidence manifest, and policy under a short journal lock, then release it before provider initialization, tools, or tests. Reacquire the lock only to record bounded lifecycle changes or commit a result. Fence finalization using the task revision, request identity, manifest digest, and worker lease generation.

The protected listener must accept independent connections concurrently with bounded resource use. Scheduling limits and short per-journal locks replace global serialization across model execution. One active review per task prevents redundant racing completions; unrelated tasks can be read and updated while review work proceeds.

### 3.4 Reuse verified evidence, not untrusted conclusions

Retain requirement-level verifier receipts. A receipt binds an independently observed result to the original requirement, exact source/artifact inputs, command/environment dependencies, policy version, execution identity, proof level, and validity rules.

On retry, the coordinator identifies potentially reusable receipts. The independent verifier must accept their authenticity, scope, dependency closure, and freshness before reusing them. It reviews changed, failed, missing, expired, or invalidated requirements and the overall integration relationship. It must not blindly accept a cached overall PASS.

Source manifests must account for dirty tracked files and relevant untracked files, not just `HEAD`. Changes to dependency locks, toolchain, test preconditions, environment, instructions, or verifier policy can invalidate a result. Unknown dependency scope forces conservative re-execution. Live service assertions require fresh evidence or an explicitly bounded validity policy; a mocked-local receipt never becomes live proof through reuse.

### 3.5 Expose progress and stage timing

Connect verifier events to the parent session event stream. Report the review ID, queue state, stage, completed requirement count, bounded tool activity, heartbeat, and final outcome. Do not stream secrets, raw credentials, or private reasoning. Durable terminal state remains queryable if streaming is unavailable.

Measure admission, queue wait, provider resolution, model wait, tool execution, evidence checks, finalization, and total time independently. The initial objective is predictable admission and visibility, not a promise that independent reasoning will finish in milliseconds.

### 3.6 Keep control and authorization intact

Do not disable independent verification, auto-approve on timeout, reinterpret unavailable as success, or let models increase budgets. Cancellation, pause, exhausted budgets, and explicit user stop requests remain authoritative through the shared runtime control owner. A caller disconnect is not itself cancellation of an already admitted durable job.

The protected service continues to choose the workspace, reviewer executable, storage namespace, and confinement policy. Client input cannot select them. No direct write/delete/import capability is added to the model-facing protocol.

## 4. Consistency and failure rules

- A duplicate request with the same identity and immutable payload returns the existing review without starting another worker or reserving another charge. This is internal idempotency, not a claim of exactly-once provider billing after a crash; ambiguous external outcomes remain explicit and must be reconciled. Reusing an identity with different content is an error.
- A new completion request cannot silently replace an active one. Explicit cancellation/supersession must be authorized and recorded.
- A changed task, invalidated input manifest, or fenced-out worker yields `stale`, never `done`.
- A crash after durable finalization but before acknowledgment is recovered by replay and idempotent retry, not a second completion event.
- A crashed running worker can be retried only under a new lease generation and remaining configured budget. An expired or exhausted job becomes `unavailable`, not an infinite retry loop.
- Review acceptance attests the identified immutable snapshot. It is not a claim that an externally mutable workspace will remain unchanged forever. Current-proof checks must revalidate inputs before reuse.
- New journal events require a reader-first version rollout. Unsupported versions fail explicitly; older binaries must not discard unknown authoritative events.

## 5. Alternatives considered

| Alternative | Decision and reason |
| --- | --- |
| Remove verification from `done` | Rejected: fast but destroys the completion invariant. |
| Lower model/tool limits globally | Rejected as the primary remedy: increases unavailable reviews and does not remove synchronous waiting or improve visibility. |
| Add only a spinner/heartbeat | Useful first rollout step, but does not avoid repeated work or protected-service blocking. |
| Run reviews in detached memory-only tasks | Rejected: process exit loses work, duplicates become possible, and acknowledgment can outlive authority. |
| Cache an entire PASS by task ID or Git commit | Rejected: misses dirty files, environment changes, policy updates, and external evidence freshness. |
| Move task completion authority entirely to SQLite now | Deferred: unnecessary storage migration; versioned journal events and derived indexes are sufficient for this decision. |
| Proposed durable coordinator + verified receipt reuse | Selected: addresses latency, repeated work, and observability while preserving verification. |

## 6. Consequences

**Benefits:** prompt acknowledgment, visible ongoing work, bounded concurrency, no global review lock, fewer unchanged checks, and auditable recovery.

**Costs and risks:** a more complex lifecycle, journal/schema migration, stale-result handling, receipt retention and dependency tracking, explicit client capability handling, and a long-lived native owner. Incorrect cache invalidation is a correctness/security bug, so reuse starts disabled until adversarial invalidation tests meet the TRD gates. Extra workers may increase spend; concurrency remains bounded and uses existing human-controlled budgets.

## 7. Rollout and rollback

1. Add timing and progress while retaining synchronous semantics.
2. Add reader support, durable lifecycle, idempotency, leases, and fenced finalization; test crash recovery with reuse disabled.
3. Enable asynchronous admission only for capable TUI/CLI/API clients and a compatible coordinator/service. Keep old clients on the synchronous adapter.
4. Remove protected global head-of-line blocking under concurrency and confinement tests.
5. Enable verified evidence reuse in shadow comparison, then gradually for deterministic checks. External evidence reuse remains opt-in and freshness-bounded.

A human-controlled flag can stop new asynchronous admissions and receipt reuse. Drain or cancel active jobs through their owner; keep state readers and status queries available. Roll back to the compatible synchronous adapter, not to an older binary that cannot read lifecycle events. Never erase audit events or convert outstanding jobs to success during rollback.

## 8. Acceptance and open decisions

Implementation is accepted only against the numbered requirements and scenarios in the [TRD](trd-task-verification-lifecycle.md), including adversarial invalidation and protected-mode tests. Benchmark targets in the TRD are proposed, not measured achievements.

Before activation, maintainers must approve the native coordinator hosting model, capability/version identifiers, deployment-specific concurrency/budget policy, receipt retention, and permitted live-evidence validity windows. Unknowns default to synchronous compatibility or re-verification, not reduced assurance. This ADR does not select a provider/model or expand spending authority.