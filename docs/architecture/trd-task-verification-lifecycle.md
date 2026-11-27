# TRD: Responsive task verification without weakening completion

- **Status:** Proposed technical requirements — no implementation or live performance claim.
- **Date:** 2026-11-25
- **Architecture decision:** [ADR: Durable, observable task-completion verification](adr-task-verification-lifecycle.md).
- **Scope:** Native and protected `session_task` review execution; TUI, CLI and API adapters.
- **Implementation tracking:** [Source progress and delivery limits](task-verification-progress-status.md); the requirements below are not waived by partial implementation.
- **Normative terms:** MUST/MUST NOT are required behavior. SHOULD describes a default that needs a documented exception. Values identified as proposed targets require benchmark confirmation.

## 1. Problem, goals, and exclusions

The [observed diagnosis](../../artifacts/session-task-latency/diagnosis.md) recorded ordinary task operations taking approximately 0.02–1.09 seconds, while three completion attempts took 180.586, 136.365, and 161.538 seconds. Those are call/result persistence gaps from one session, not production percentiles or isolated execution timings.

The design MUST (1) stop holding an ordinary tool call open for the whole review when the client supports asynchronous review, (2) expose review progress, (3) avoid rechecking unchanged independently verified evidence, and (4) preserve the completion gate and storage authority.

Out of scope: bypassing verification; automatically raising budgets; changing account credentials; selecting a new model/provider; treating cached mocked checks as live proof; rebuilding or deploying the CLI as part of this documentation task. Speeding up every model request or filesystem operation is not promised.

## 2. Current constraints and proposed ownership

The diagnostic-baseline integration points below are responsibilities, not a requirement to expand already oversized files. New implementation modules MUST follow the repository's SRP and file-size rules.

| Owner / source | Current responsibility | Proposed change |
| --- | --- | --- |
| [Task tool](../../crates/codetether-session-task/src/handlers/task_review.rs) | Synchronously checks completion | Validate admission, negotiate response contract, provide review queries/cancellation |
| [Native task adapter](../../crates/codetether-native-goal-tools/src/task_review.rs) | Creates independent verifier | Submit to native coordinator; retain synchronous adapter |
| [Goal/task core](../../crates/codetether-goal-core/src/log.rs) | Journal identity and replay | Versioned review events, task revisions, compound finalization replay |
| Proposed review coordinator module/crate | Not present | Durable scheduling, idempotency, leases, invalidation, finalization; no frontend rendering |
| [Verifier runtime](../../crates/codetether-goal-verification/src/runtime/execute.rs) | Provider resolution and agent loop | Consume a review plan, emit structured progress and requirement receipts |
| [Verifier loop adapter](../../crates/codetether-goal-verification/src/runtime/application/execute.rs) | Calls agent loop without progress sink | Connect event channel, cancellation and budget accounting |
| [Protected store](../../crates/codetether-task-store-service/src/store.rs) / [server](../../crates/codetether-task-store-service/src/server.rs) | Serial request validation and append | Service-owned jobs; concurrent bounded connections; short per-journal locks |
| [Protected client](../../crates/codetether-task-store-client/src/protocol.rs) | Read/append protocol | Versioned capability, submission, query and cancellation operations |
| Session runtime and frontend adapters | Controls, events, rendering | Pending-review state, visible progress, no false final completion |

The shared coordinator MUST depend on typed storage/verifier/event interfaces, not the TUI or an entire application tool registry. Native and protected adapters supply those interfaces. The existing [shared session runtime](session-runtime.md) remains the owner of pause, cancellation, and continuation authority.

## 3. Invariants

- **INV-01:** A task is `done` only after an independently issued passing result is durably and conditionally committed for that task's current review inputs.
- **INV-02:** Submission success, queued work, a partial PASS, a cached receipt, timeout, cancellation, or verifier unavailability is never completion.
- **INV-03:** The original saved task and revision history remain authoritative. A worker cannot shrink requirements to fit a result or rewrite a receipt.
- **INV-04:** Protected storage remains service-owned. An unavailable configured service never switches to writable local authority.
- **INV-05:** A result from a stale lease, task revision, policy, or manifest cannot mutate current completion state.
- **INV-06:** Existing human-controlled budgets, approval restrictions and stop/pause decisions apply to every queued and running review.
- **INV-07:** No network call, model request, subprocess wait, or test suite runs while holding an authoritative journal/store lock.

## 4. Protocol and user-visible behavior

### FR-01: Capability negotiation and compatibility

Introduce an explicitly versioned `task-review-v2` capability. Exact wire names below are proposed interfaces, not existing commands. The runtime MUST advertise asynchronous semantics only when the client, coordinator, storage reader/writer, and protected service (when selected) all support them.

For a v2-capable caller, `task_status` with `status: done` MUST submit a review, not directly append done. For a legacy caller, the compatibility adapter MAY await the same job outside storage locks, but MUST preserve the legacy rule that success means verified completion. On timeout it returns a pending/unavailable response with the review ID, not success. It MUST NOT create a second job when the caller retries.

Runtime prompts, tool descriptions, TUI/CLI renderers and terminal-answer gates MUST be updated before this mode is enabled. A v2 command can be handled successfully while its task is still pending; consumers MUST inspect the typed completion field instead of equating `ToolResult.success` with a completed task. Old consumers must never receive the new acknowledgment disguised as old success.

### FR-02: Admission contract and idempotency

The runtime supplies a stable retry/request ID, authenticated session/namespace, task ID, expected task revision, evidence manifest/reference, and requested review policy. The model cannot override injected identity or the service's workspace/reviewer selection. The same request ID plus the same canonical payload MUST return the existing job. The same ID with different payload MUST return `REVIEW_IDEMPOTENCY_CONFLICT`.

An illustrative v2 response is:

```json
{
  "protocol": "task-review-v2",
  "accepted": true,
  "completion": "pending",
  "task_id": "T-123",
  "task_revision": 7,
  "review_id": "R-456",
  "review_state": "queued",
  "retry_after_ms": 1000
}
```

Admission MUST validate task existence, revision, evidence presence, authority, size limits and queue capacity without invoking a provider. Acknowledgment MUST follow durable `ReviewRequested` persistence. A timeout or connection loss before acknowledgment has an unknown admission outcome: retry with the same request ID to discover it. Do not generate a new ID automatically.

### FR-03: Query, events and cancellation

Proposed `review_status(review_id)` returns durable state, task status/revision, stage, progress sequence, timestamps, deadline, safe findings and receipt references. `list` may include a concise pending-review summary but MUST remain a metadata operation. Queries MUST enforce the same session/namespace authorization as admission.

Proposed `review_cancel(review_id)` requests cancellation through the owner and is idempotent. It cannot roll back an already committed completion. Explicit task cancellation fences active review before changing task status. A disconnected client does not cancel a job. Explicit user stop/pause and runtime-budget restrictions do propagate to the job through the existing control plane.

Polling clients obey `retry_after_ms`, back off while unchanged, and cap polling at one request per second by default. Event-capable clients subscribe instead. Neither query nor reconnect launches another verifier.

## 5. Durable model and state machine

### FR-04: Review record

Each review MUST retain:

| Field group | Required data |
| --- | --- |
| Identity | Schema version, review ID, stable request ID, task ID, authenticated owner namespace, canonical workspace identity |
| Fencing | Task revision, requirement-set digest, evidence/source manifest digest, verifier-policy version, lease generation |
| Execution | State/stage, creation/start/deadline/finish times, cancellation reason, attempt number, parent runtime/budget identity |
| Review plan | Immutable requirement IDs, required proof levels, candidate reusable receipt IDs, checks needing fresh verification |
| Result | Per-requirement verdicts, structured findings, execution identity, receipt/artifact hashes, final outcome/reason |

Requirement IDs bind to saved requirements, not model-invented substitutions. Legacy prose tasks may use deterministic source-span IDs, but the original full text remains available and missing coverage fails closed. A hash identifies bytes; it does not by itself prove a correct interpretation of the requirement.

Distinguish the immutable **submission descriptor digest** (used for admission/idempotency) from the **bound input manifest digest** (used for verification). The latter may be absent while queued. A `ReviewInputsBound` event records the independently captured snapshot and manifest before any reusable receipt is accepted or any result finalized. A caller-supplied digest is only a claim until the owner verifies its bytes. Input capture failure ends as unavailable/stale; it never creates a verified snapshot implicitly.

### FR-05: Transitions

```text
queued -> running -> finalizing -> passed
queued/running/finalizing -> failed | unavailable | cancelled | stale
running --worker loss--> queued (new lease, bounded retry, original deadline)
```

`failed` means the independent reviewer found unmet requirements. `unavailable` means infrastructure, transport, parse failure, exhausted execution allowance, or missing reviewer capacity prevented a verdict. These MUST remain different for retries and accounting. Partial findings may survive either outcome but cannot establish done.

Task status stays unchanged during review. At most one active review is allowed per task revision; submitting a different payload while one is active returns `REVIEW_ALREADY_ACTIVE` with its ID. Replacing it requires explicit authorized cancellation/supersession. Terminal review records remain immutable; a new attempt receives a new review ID and may reference prior receipts.

### FR-06: Journal, crash consistency and replay

Extend the authoritative journal with versioned `ReviewRequested`, lease/stage, terminal-result and cancellation events. Represent successful finalization as **one compound event** that binds the passing review and the task's transition to done. Replay MUST apply both effects together; never acknowledge two independent best-effort writes as atomic.

Serialize appends per journal, including across cooperating processes. Maintain both journal sequence and per-task revision; activity on an unrelated task must not invalidate a review unnecessarily. The finalization check and append occur within the same serialized writer operation. An index/SQLite projection may accelerate reads and scheduling but MUST be rebuildable from authoritative events.

Reports or manifests too large for an event are stored as immutable content-addressed artifacts: write temporary file, flush, atomically publish, sync the directory, then append its reference. A referenced missing/corrupt artifact is an explicit error, not permission to reuse an unverifiable result. Preserve current strict malformed/truncated-journal handling; recovery MUST NOT silently trim contrary evidence. Test interrupted writes and document the supported filesystem durability assumptions.

After restart, replay pending jobs. Expired leases are reclaimed with a higher generation and bounded remaining allowance. A late old worker can store diagnostic output but cannot commit. A lost acknowledgment after durable commit returns that original result on retry, with no duplicate done event or second provider run.

## 6. Scheduling, controls and race safety

### FR-07: Bounded scheduling without global blocking

Proposed starting defaults are two concurrent reviews per coordinator, one active review per task, at most 32 queued jobs per coordinator, and at most eight queued jobs per authenticated session. These are tunable **operator policy**, not model-controlled spending knobs. Admission above capacity returns `REVIEW_QUEUE_FULL` quickly; it does not silently drop work.

Use fair scheduling between sessions. Acquire/release journal locks only for snapshots and durable state transitions. Protected connection handling MUST run independently of review execution; a slow review for A cannot block reads or a normal status update for B. Test both same-journal/different-task and different-journal workloads.

The native owner must outlive a model turn. If a one-shot CLI exits, either a compatible runtime owner retains the job or it remains durably queued for the next owner; the CLI MUST show that no worker is currently available. It MUST NOT claim background progress from an in-memory task that dies with its process. A single fenced lease owner per native coordinator instance prevents two CLI processes from executing the same job.

### FR-08: Deadlines, budgets and cancellation

Separate admission timeout, client wait timeout, queue deadline and execution deadline. Proposed default maximum job lifetime is 600 seconds from admission, including queue time; it is always reduced by the existing parent budget/deadline and operator limits. The protected subprocess currently has a 120-second external limit; v2 MUST either retain it as the effective execution cap or change it through explicit operator configuration. The API reports the effective deadline rather than promising the native 600 seconds in protected mode.

Deduplicate internal usage records by execution ID. Idempotent query/retry does not reserve or start a duplicate model run. If a process dies after a provider accepts a request but before its usage/result is recorded, external execution or billing may be uncertain: retain an `outcome_unknown` record and reservation, reconcile through provider-supported request identity where available, and do not claim exactly-once external billing. A replacement request requires the remaining authorized budget; the system must not silently replay non-idempotent side effects.

Bound automatic worker-loss recovery to one retry by default; never reset the original deadline/budget on requeue. Retry only operations whose safety is established; otherwise stop as unavailable and expose the uncertainty. A new user request remains subject to the same human-authorized budget.

Cancellation must fence finalization immediately, then interrupt providers/tools through existing runtime controls and kill confined subprocess descendants after a proposed five-second grace. Race ordering is determined by durable serialized transitions: if finalization committed first, cancellation reports already completed; if cancellation committed first, no later PASS can mark done. Paused jobs retain identity/deadline and do not execute further steps until authorized resume.

### FR-09: Snapshot and finalization checks

Capture or reference an immutable review snapshot containing actual dirty tracked content and relevant untracked content. A plain checkout of `HEAD` is not equivalent to the submitted worktree. Use CodeTether-managed worktree/snapshot facilities under the workspace's managed location, never arbitrary temporary Git worktrees or direct `git worktree add` from a tool.

Before accepting a result, revalidate task revision, review ID, lease generation, effective verifier policy, and required input manifest. Changed inputs produce `stale`; the result remains historical evidence. Repeated snapshot mutation or an incomplete dependency manifest prevents reusable approval.

Completion attests a specific snapshot. Cooperating workspace writes use runtime leases; noncooperating external filesystem changes can occur after a check. Do not claim permanent atomicity between the journal and arbitrary external writers. Recheck the manifest whenever presenting a prior receipt as proof of current code; changes invalidate its current applicability, not its historical record.

## 7. Safe incremental verification

### FR-10: Receipt contents and authority

A reusable receipt MUST be emitted by an authenticated independent verifier execution, not by the worker making the completion claim. Store original requirement ID/text digest, verdict, required/observed proof level, exact inputs and dependency closure, command/arguments, toolchain/runtime/environment fingerprints, exit state, stdout/stderr artifact hashes, reviewer identity/policy version, timestamps and freshness policy.

Protected mode stores receipts within the service authority and accepts only service-issued identities. Local mode retains existing local trust limits and MUST NOT present a local receipt as service-authenticated proof. Imported worker-supplied reports may be candidate evidence but require independent verification.

### FR-11: Invalidation and coverage

| Change or uncertainty | Required action |
| --- | --- |
| Requirement wording, scope, expected proof level or relevant policy changes | Invalidate affected receipts; re-derive coverage from original requirements |
| Relevant tracked or untracked bytes, dependency lock, build features, compiler, test data or environment changes | Re-run dependent checks |
| Dependency closure unknown | Use a conservative whole-workspace/build-input digest or re-run; do not guess independence |
| Missing artifact, mismatched digest, symlink escape, unsafe path, or non-atomic snapshot | Refuse reuse and report reason |
| Test-order dependence, nondeterminism, time/randomness-sensitive check | Fresh execution unless a reviewed reproducibility rule explicitly permits reuse |
| Live service/account/schema state or time-limited external evidence | Fresh check by default; explicit operator-approved expiry may allow bounded reuse |
| Receipt is failed, partial, unavailable, or was issued at a weaker proof level | Cannot satisfy a passing requirement; may guide the next review |

Normalize paths within the authorized snapshot, resolve symlinks, and reject secret-bearing or unauthorized paths rather than harvesting them for fingerprints. Hashes of secrets are not safe telemetry; use non-secret configuration identities or force re-verification for sensitive dependencies.

The reviewer receives a coverage map and the original requirements. It MUST independently validate receipt applicability and the combined end-to-end claim. All required nodes and cross-component interactions must be covered before a passing result. Requirement-level caching must not hide an untested journey. Incomplete/malformed structured output yields unavailable/failed as appropriate, never an inferred PASS from prose.

Receipt reuse requires an explicitly versioned verifier charter that recognizes authenticated prior observations. The current charter's instruction to personally recheck every claim must not simply be ignored. Roll out the charter and structured-result validator together, invalidate incompatible receipts, and keep reuse disabled for older verifiers. The verifier still independently checks provenance, input equivalence and complete requirement coverage on each attempt.

### FR-12: Baselines and retention

When a requirement is preservation of pre-existing work, collect its baseline **before** implementation through the relevant workflow. A missing historical baseline cannot be invented at review time. An original complete mutation audit may serve as explicitly described evidence where the requirement permits it; path presence alone is not byte-preservation proof.

Retain immutable reports, receipts, command outputs and necessary manifests at least as long as any authoritative completion references them. A retention/GC operation may remove unreferenced data only under operator policy and must leave a tombstone/invalid status for deliberately expired reusable evidence. It MUST NOT delete contrary evidence merely to obtain approval.

## 8. Progress, diagnostics and metrics

### FR-13: Progress contract

Emit monotonic per-review events for `admitted`, `queued`, `provider_resolution`, `review_started`, `requirement_started`, `tool_started`, `tool_finished`, `requirement_result`, `finalizing`, and terminal outcomes. Events include review/task IDs, sequence, safe stage/requirement identity, timestamps, counts, and elapsed duration. User-visible activity is bounded and sanitized; private reasoning and secret values are excluded.

Send a heartbeat at most five seconds after inactivity and keep the durable query useful when subscribers disconnect. Event buffering MUST be bounded; coalesce repetitive progress, never lose durable terminal state. On reconnect, resume from sequence when retained or request the latest snapshot. Do not force journal fsync for every token/progress tick; persist semantic transitions and final outcomes, while high-frequency progress may be ephemeral.

TUI shows `review queued/running`, the current stage and elapsed time; CLI/API provide the review ID and honest pending state. The ordinary agent loop may continue unrelated authorized work, but it MUST NOT announce the overall objective as verified while required reviews remain pending.

### FR-14: Telemetry

Capture separate histograms/counters for admission, durable append, queue wait, snapshot/hash work, provider resolution, model wait, tool/test execution, receipt validation, finalization, total duration, rejected admission, stale results, cancellations, lease recovery, receipt hit/miss/invalidation reason, and duplicate suppression.

Tag low-cardinality dimensions such as operation, storage mode, stage and outcome. Put high-cardinality IDs in correlated traces/events, not metric labels. Record requested and resolved model identity without inferring it from generated text. Preserve error categories; slow storage, queueing, unavailable provider, rejected review and tool timeout must be distinguishable. Never log credentials or full secret-bearing manifests.

## 9. Proposed performance targets and measurement

All targets below are **unmeasured design goals**, not claims about current code or live deployments. Correctness gates take precedence. Report hardware, filesystem, storage mode, journal size, queue depth, feature policy, sample count, and p50/p95/p99; exclude warm-up samples explicitly and retain raw timings.

| Workload | Proposed target |
| --- | --- |
| W1: warm local coordinator, 1,000 journal events, <=64 KiB inline request, precomputed manifest reference, 1,000 sequential operations | Admission p95 <=250 ms; metadata read/update p95 <=100 ms |
| W2: same load through loopback protected service with durable writes, 1,000 operations | Admission p95 <=500 ms; metadata read/update p95 <=250 ms |
| W3: two reviews blocked in injected 30-second reviewer calls, 16 clients query/update unrelated tasks | Meet W1/W2 metadata targets; no wait for reviewer completion; full queues reject within admission target |
| W4: connected subscribers under W3 | p95 event delivery <=1 second after stage emission; no unexplained heartbeat gap >5 seconds on a healthy connection |
| W5: retry where 9 of 10 deterministic requirements have valid receipts | Zero reruns of the nine unchanged checks; stale/failing receipt rerun rate 100%; at least 50% fewer verifier tool executions than full review on the same fixture |
| W6: cancel an admitted/running job with a killable test subprocess | State fenced within 1 second; process tree stopped within 5-second grace plus measured scheduler overhead |

Manifest creation is separately timed and is **not hidden** inside these small admission targets. A request without a prepared manifest may queue a snapshot stage; acknowledgment must clearly indicate that evidence has not yet been examined. Admission cannot claim a stable manifest before hashing/snapshot work finishes. No fixed end-to-end target is imposed on real LLM latency; evaluate median/p95 total review improvement on a controlled corpus without reducing coverage.

## 10. Acceptance scenarios and TDD plan

Implementation starts with failing tests for the saved behaviors. These are proposed test cases, not tests claimed to exist or pass. Inject clocks, reviewers, stores and provider effects for deterministic tests; use real local process/socket/filesystem boundaries for integration checks.

| ID | Given / When / Then | Layer and proposed test home |
| --- | --- | --- |
| AT-01 | Given a blocked reviewer, when v2 completion is submitted, then durable pending acknowledgment returns before reviewer release and task is not done | Coordinator unit + task-tool integration |
| AT-02 | Given a legacy client, when completion review is pending, then no success-as-done is returned; timeout/retry resolves the same job | `codetether-session-task/tests` |
| AT-03 | Given the same request ID/payload, when concurrent retries arrive, then one job executes; different payload produces conflict | Coordinator concurrency tests |
| AT-04 | Given PASS for the current snapshot, when finalization commits, then review passed and task done appear atomically after reopen | `codetether-goal-core/tests` + coordinator crash tests |
| AT-05 | Given task/policy/manifest changes or lease replacement, when a late PASS arrives, then it is stale and cannot mark done | Coordinator race tests |
| AT-06 | Given review A holds a provider call, when B is read/updated in the same and different journals, then B is not blocked on A | Protected socket + local coordinator integration, W3 |
| AT-07 | Given a worker crash or lost acknowledgment, when owner recovery/retry occurs, then leases are fenced, one task completion is committed, internal usage is deduplicated, and unknown external usage/side effects remain explicit rather than silently replayed | Process-kill/reopen integration |
| AT-08 | Given valid unchanged receipts, when a retry occurs, then their applicability is independently checked but their tools are not rerun; combined journey still reviewed | Verifier runtime tests, W5 |
| AT-09 | Given changed dirty/untracked files, environment/toolchain/lockfile, missing artifacts or forged receipts, when reuse is attempted, then dependent approval is invalidated | Adversarial receipt tests |
| AT-10 | Given mocked or expired external evidence, when live proof is required, then completion is refused without fresh authorized evidence | Verifier contract tests |
| AT-11 | Given progress and subscriber loss, when clients reconnect or switch to query, then pending/terminal states remain honest and secrets never appear | Session-event/TUI/CLI/API integration |
| AT-12 | Given cancellation racing finalization or a user pause/budget stop, when execution continues, then durable ordering and existing control authority prevail | Runtime-control integration |
| AT-13 | Given protected storage is configured, when it fails or a client forges workspace/reviewer/receipt identity, then the request fails closed with no local bypass | `codetether-task-store-service/tests` |
| AT-14 | Given old/new client and event versions, when rolling forward/back, then unsupported writes fail explicitly and active jobs are drained/cancelled without losing history | Protocol/journal migration integration |
| AT-15 | Given full queues or high-rate progress, when load increases, then memory remains bounded, admission is explicit, and terminal results remain queryable | Load/backpressure tests, W1–W4 |
| AT-16 | Given truncated journal writes or corrupt referenced artifacts, when recovery runs, then no silent repair or inferred approval occurs | Storage fault-injection tests |

Use focused package tests and formatting checks during implementation. Example existing-package commands: `cargo test -p codetether-session-task`, `cargo test -p codetether-goal-core`, and `cargo test -p codetether-task-store-client -p codetether-task-store-service`. Add a focused command for the eventual coordinator package once named. CI owns broad build/type coverage; this document does not authorize a local workspace build. Protected isolation tests need the appropriate Linux fixture, and real provider/deployment tests are a separately labeled rollout gate, not a prerequisite for this document.

## 11. Delivery phases and release gates

1. **Visibility first:** add FR-13/14 stage events and timing with current synchronous behavior. Gate: AT-11 and baseline W1/W2 measurements.
2. **Durable owner:** implement FR-04–09 with reuse disabled and test-only asynchronous admission. Gate: AT-03–07, AT-12, AT-16.
3. **Versioned clients:** implement FR-01–03 across TUI/CLI/API and prompts/terminal gates. Gate: AT-01/02/11/14; no pending acknowledgment mistaken for done.
4. **Protected concurrency:** implement FR-07/13 authority-preserving socket and scheduling changes. Gate: AT-06/13/15 and W2/W3; confinement retained.
5. **Incremental review:** implement FR-10–12 in shadow mode, comparing full and reused review outcomes. Gate: zero false approvals across AT-08–10 corpus; W5 improves work count. Then enable deterministic receipt reuse gradually by operator policy.
6. **Operational activation:** approve effective deadlines/concurrency, native owner lifecycle, retention and external freshness policies; canary and measure real latency, errors and spend. Stop rollout on false completion, lost job, authority bypass, or uncontrolled resource growth.

Rollback disables new v2 admission/reuse first, then drains or cancels jobs. Keep compatible journal readers, result queries and the synchronous adapter. Preserve immutable reports and events. Do not downgrade to a binary that cannot interpret newly written review events, and never rewrite queued/failed jobs to done to simplify rollback.

## 12. Definition of done for the eventual implementation

Every invariant and AT scenario has reproducible evidence at its stated layer; W1–W6 results are reported with limitations; old-client behavior is preserved; protected authority and human controls are unchanged; no stale/forged/lower-level receipt grants completion; crash/reconnect/cancellation are exercised; docs and schemas match shipped behavior. Distinguish static/local, mocked-local, focused CI-like and live deployment evidence in the release report. The present ADR/TRD deliverable requires document consistency and source/link review only, not those future runtime results.