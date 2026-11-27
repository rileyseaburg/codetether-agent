# Task verification: source progress and delivery limits

This is an implementation ledger, not a replacement for the
[ADR](adr-task-verification-lifecycle.md) or
[TRD](trd-task-verification-lifecycle.md). Their full acceptance criteria remain
in force.

**Validation level: not-run for the new progress and reader-first protocol
edits.** The user prohibited sub-agents, then further tests, then checks/builds.
Earlier local results concern earlier source revisions, not these edits or a
deployment. Source descriptions below are not execution evidence.

## Synchronous verifier progress

The source connects the existing independent verifier to its calling tool:

1. The shared tool execution wrapper creates a metadata route from the runtime's
   event sender and tool-call ID. Model input cannot choose that outer identity.
   Sequential and parallel native tools both use this wrapper.
2. A future-local scope isolates concurrent invocations. Explicitly unrouted
   nested calls mask parent routing. Spawned tasks do not inherit the scope;
   a reporter may capture its route while inside the owning scope.
3. Scope return, unwind, or cancellation closes every clone of that route,
   including cancellation before the scope's first poll. Delivery uses a
   bounded channel's nonblocking send; a full or closed channel drops telemetry.
4. The existing verifier ticket keeps the actual requested/resolved routing
   identity. A per-execution reporter publishes finite stages, coarse tool
   categories, monotonic elapsed durations, sequence, and observed tool counts.
   An older execution cannot replace the process-global latest observation.
   Its invocation-scoped live route is independent of that projection.
5. A five-second heartbeat and a bounded 64-event loop bridge run inside the
   review future. Neither creates detached verifier execution. Only finite
   categories/counts are projected: no tool arguments/output, evidence text,
   credentials, or private reasoning enter the progress envelope.
6. Shared chat handling renders allowlisted stage/counter/duration text. A
   reviewer PASS says it is awaiting task state; it does not set the task done.

The version-one `verifier_progress` envelope contains `version`,
`verification_id`, and `progress`. The execution ID is **not** a new durable
review-job ID or authority to complete a task. Observation remains latest-only,
not a durable per-review status store. Tool counts can undercount when upstream
events are dropped; they are not verified requirement coverage.

### Persistence boundary

Metadata containing **only** the known version-one envelope is transient in
`SessionEvent::is_durable`. The session bus retains live delivery without
writing each heartbeat to its durable sink. The CLI run-event drain separately
recognizes this case: it retains requested JSONL output, but does not append
these events to thread history. The generic thread mapper still maps them for
live/realtime consumers.

Ordinary metadata, mixed metadata containing audit/result fields, unsupported
versions, and tool-completion records keep their existing persistence behavior.
Authoritative task/review journal events are unchanged. Telemetry is lossy and
never a substitute for durable task state or a receipt.

## Protected protocol rollout

The protected client recognizes strict, versioned capabilities, submission,
status, and cancellation operations. The default service reports
`supported: false` and refuses asynchronous review operations. Existing
read/append replies omit absent review capability metadata. These source changes
are reader-first compatibility scaffolding, **not an enabled service-owned
review executor**. Native production hosts likewise do not opt into the
coordinator merely because a caller supplies a protocol marker.

## Regression sources and remaining delivery work

Unexecuted regression sources cover observation identity and terminal fencing,
heartbeat/cancellation, redacted projection, scoped metadata routing, finite
presentation, transient event classification, the CLI run-drain persistence
boundary, and disabled protected-protocol compatibility. No test, formatting,
lint, or separate type-check success is asserted. The authorized local installer
build is recorded below; it is not behavioral acceptance.

The full TRD is not delivered by progress plumbing. Open work includes enabled
native and protected job ownership in production embeddings, authenticated
admission and control integration acceptance, every frontend's completion
boundary, end-to-end receipt policy/retention, complete stage/cost accounting,
and remaining acceptance/failure/recovery scenarios. Source APIs alone do not
establish those runtime outcomes.

The SQLite writer investigation is separate. Its local evidence remains in
`artifacts/session-writer-contention/README.md`; it does not identify the
original incident's lock holder or establish a live fix. The baseline remains
in `artifacts/task-review-v2/baseline.json`. The local installation below does
not establish service activation or full-TRD acceptance.

## Retained input and runner integration

**Validation level: not-run.** Subsequent implementation connects trusted
input-source and native/protected runner interfaces without enabling production
admission. Native ownership retains the exact session control execution and
journal; protected ownership retains the service-selected workspace, executable,
policy and private store. Command cancellation targets the bounded local helper,
not an already accepted remote provider request.

`codetether-review-evidence::Snapshot` captures an explicitly authorized regular
file selection under `.codetether-worktrees/review-snapshots`. Its identity binds
selected source bytes, file modes and nonsecret environment/toolchain/policy
identities. Selected dirty/untracked files are included without using a HEAD
checkout. Copies, manifest, ready marker and containing directories are synced;
published trees are read-only. Existing/partial/tampered publications are refused,
never silently repaired or deleted. Reopening checks the exact tree and manifest.

`codetether-review-coordinator::ManagedInputs` supplies these snapshots through
the existing trusted `InputSource` interface and re-captures current inputs at
each fence. It does not discover dependencies, scan secrets, enable receipt reuse,
or make worker-supplied selections authoritative. The owner must supply a complete
authorized closure and replace it when dependencies change. Unix no-follow opens
are required; other platforms currently refuse this snapshot implementation.

Read-only modes are not protection from the filesystem owner/root, and source
rechecks cannot guarantee a transaction against noncooperating external writes.
No crash, race, cancellation, cross-platform or end-to-end acceptance result is
asserted for these source changes.

## Receipt-aware policy and shadow comparison

**Validation level: not-run.** The `goal-verification::incremental` source API
binds an owner-created coverage map to the original saved task, including its
exact text and a mandatory whole-journey node. It does not discover omitted
requirements or dependencies. The trusted owner remains responsible for the
complete requirement/interaction map and independent receipt authority.

The `task-review-receipts-v1` charter and strict JSON result contract are selected
together. Ordinary verifier calls retain their legacy charter and result parser.
Unknown policy support fails closed; constructing a coverage plan never opts an
existing client into reuse. Coverage validation rejects malformed, missing,
duplicate, extra or changed nodes, mismatched categories, and unoffered or
no-longer-applicable receipts. Interaction and whole-journey nodes require fresh
review rather than a receipt. Structured observations preserve their actual
required and observed proof categories.

`runtime::review_receipts` retains the original model response even if structured
validation rejects it. `incremental::review_task_shadow` runs the ordinary fresh
review first and returns its verdict, identity and report separately from the
advisory structured comparison. A disagreement or unavailable shadow does not
replace the fresh decision. Neither entry point writes task or goal state.

Native verifier declarations expose an explicit `review_task_shadow` method
using the same configured workspace/model and native application runtime.
Existing verifier-trait calls and coordinator defaults remain unchanged. The
owner must keep both executions under its original control, input fences and
total deadline and retain both reports, including contrary outcomes. There is
no detached shadow worker, automatic receipt issuance, default reuse activation,
or new retention/garbage-collection operation in this path.

This is a source contract, not a claim that a provider ran, that receipt reuse
improves latency, or that the comparison corpus has no false approvals. Those
acceptance scenarios remain **not-run** under the user's restrictions.

## Explicit tool contract and retained submission identity

**Validation level: not-run.** `SessionTaskTool::new()` and the default catalog
retain the legacy schema and synchronous completion semantics. Model-supplied
protocol markers cannot switch that tool into asynchronous acknowledgment.
`SessionTaskTool::review_v2()` is an explicit embedding choice, not a production
rollout flag. Its description distinguishes successful request handling from
`completion: pending`, `not_complete`, and `complete`, and exposes status/cancel.
Host authority is still required; unavailable v2 authority never falls back to
legacy verification or local storage.

The embedding retains a `ReviewSubmission` and uses `with_review_submission`
around one completion invocation. This future-local scope binds session, task,
request ID and observed revision independently of model input. Missing or
mismatched bindings fail before journal dispatch. `None` masks an outer binding;
spawned tasks do not inherit it. This scope supplies identity, not an execution
lease, owner authority, or spending permission.

`ReviewOwner::submission` derives the descriptor from its authorized native
journal. An existing request preserves its original reviewed revision, including
after a lost completion acknowledgment. A new request uses the observed current
revision; any intervening change is still fenced at admission. The owner and
request must be retained across retries. No default client, native owner, service
or receipt-reuse policy is enabled by constructing this descriptor.

## Completion presentation

**Validation level: static/local source inspection; runtime acceptance not-run.**
The shared `ReviewNotice` decoder recognizes bounded v2 session-task replies,
checks their state/revision consistency and distinguishes `pending`,
`not_complete` and current `complete`. A passing historical review for an older
task revision is not current completion. Malformed recognized replies produce
an unavailable/not-established notice rather than a verified-completion label.

Live chat status, restored transcript summaries and the tool-activity header
use this interpretation. The activity panel displays pending review as unfinished,
not as a green successful task. Thread events retain raw output and transport
success alongside a separate `task_review` object. Both normal run JSONL and
the Codex-shaped event adapter preserve that object; ordinary legacy events
keep their previous shape. Presentation never mutates task/goal state, enables
asynchronous admission or replaces the final-answer and journal fences.

Rendering, reconnection and malformed-payload runtime acceptance remain
not-run under the user's restrictions.

### Final-answer retention

**Validation level: static/local source inspection; runtime acceptance not-run.**
Prompt finalization now computes the gated answer before saving history. When
the gate changes the answer, the native adapter appends that correction through
the canonical session message path, retaining the original model response as
evidence. An unchanged answer does not add another message. Only after retention
and save succeed does finalization archive and emit the live correction and
turn-end event. Retention/save errors prevent that final notification.

This addresses the former save-before-gate ordering; it does not make the task
journal and conversation store an atomic transaction against external writers.
Reopen, rendering, cancellation and save-failure scenarios remain not-run.

## Protected parent-control transport

**Validation level: static/local source inspection; runtime acceptance not-run.**
Owners require a trusted `ReviewControlSource` that supplies the authenticated
existing parent control, original deadline, and durable `usage::Recorder`. The
recorder is a required embedding capability, not a new external control service.
The standalone service supplies no such binding and keeps v2 execution disabled.

Owned snapshot reviews use a private duplex socket through the helper's stdin,
after applying the existing parent deadline and 120-second service cap.
Inherited stdin is replaced with `/dev/null`; the private duplicate is CLOEXEC
before verifier work starts. Legacy requests retain ordinary stdin handling.

Shared verifier provider/tool boundaries use the scoped proxy for readiness
requests. Observed response usage requires parent acknowledgment and skips
duplicate local helper accounting. Frames have fixed size and strict version,
sequence and operation checks; acknowledgments contain no raw parent errors.

Identity comes from the owner: the durable review ID and claimed lease form the
execution key. The recorder contract requires atomic durable charge/deduplication,
including rejection of conflicting values. Missing capabilities or failed IPC
must refuse further work, not obtain a new authority or retry a provider call.

Process isolation, pause/cancellation timing, crash-safe accounting and recovery
remain not-run. The bridge is not proof of exactly-once external billing.
External outcomes may remain unknown after loss of a response or acknowledgment.
The wider runtime acceptance remains not-run; local installation is recorded below.

## Owner-bound durable usage observations

**Validation level: static/local source inspection; runtime acceptance not-run.**
`JournalUsageRecorder::bind` retains an explicitly selected local authoritative
journal and original goal ID. Binding rejects remote routing and missing or
invalid original history; it does not install a recorder, create a lease, or
change a budget. A protected embedding supplies this capability through its
existing `ReviewControl.usage` field; generic client append rejects the event.

One versioned `GoalUsage` event carries both the incurred charge and its
execution/sequence key. Validation and append share the journal writer lock.
Identical retries append nothing and reassert journal durability before an ACK;
conflicting values, overflow and invalid usage history fail closed. Replay
retains keys after goal replacement and records late usage against the original
goal, never a replacement. Current-goal usage advances without changing status;
the existing runtime gate refuses the next step once its token budget is spent.

Ordinary accounting remains the default. The new event requires reader-first
upgrade of every journal consumer before an owner installs this recorder.
No standalone service activation, provider retry, or exactly-once external
billing claim is implied. Concurrency, restart, IPC, fsync-failure and cancellation
acceptance remain not-run under the user's restrictions. A lost external result
without observed usage remains uncertain rather than being fabricated or retried.

## Explicit legacy-success wait adapter

**Validation level: static/local source inspection; runtime acceptance not-run.**
`SessionTaskTool::review_wait` selects bounded waiting over the same v2 job.
The existing owner and retained submission scopes are required; defaults remain unchanged.
It submits once and polls outside journal locks, checking request/task/revision identity.
Only current verified completion returns success. Timeout/failure retains retry identity
without cancelling or restarting the owner job. Lost admission acknowledgments require
the original request descriptor. Native/protected retry and cancellation acceptance is not-run.

## Stored receipt lookup and bounded artifact verification

**Validation level: static/local source inspection; runtime acceptance not-run.**
`incremental::StoredReceipts` supplies the concrete signed-bundle implementation
of `ReceiptProvider`. An owner explicitly supplies current dependency selection,
nonsecret environment/toolchain/policy identities, authenticated namespace,
public trust material, and retained requirement-to-bundle/original-execution
references. No identity is accepted by trusting the candidate's own claims.

Candidate lookup and the final exact-reference recheck reopen and validate the
bundle, signature, current files, freshness, observations and output artifacts.
Inapplicable evidence is not offered; storage failures do not imply approval.
Interaction and whole-journey nodes still require fresh judgment, and actual
proof categories are not promoted. This provider enables no default caller,
signs no receipts, and changes no task or goal status. Owners must construct a
new context per invocation and retain the coordinator's final input fence.

Integrity-only artifact checks now use a fixed 16 KiB hashing buffer rather
than loading complete command outputs. Reads are capped by the opened file's
observed length plus one byte and reject content/length changes. Structured
bundle and observation reads retain their separate size limits. No evidence
is deleted or repaired. Concurrency, filesystem faults, shadow comparisons
and runtime acceptance remain not-run.

## Local dev installation — 2026-11-26

**Validation level: static/local.** The explicitly requested
`CODETETHER_INSTALL_AUTO_FIX=0 scripts/install-dev.sh` retry finished its
release build in 20m 02s and replaced both `codetether` and
`codetether-task-review` in `/home/riley/.cargo/bin` with `4.7.6-dev.104`.
The installer reported `Build succeeded.` Both the explicit user binary and
the shell-selected `codetether --version` returned `codetether 4.7.6-dev.104`.
The shell resolves `/home/riley/.local/bin/codetether`, a symlink to the updated
`/home/riley/.cargo/bin/codetether`.

Retained evidence:

- Successful installer log: `/tmp/codetether-review-install-20261126T052811Z.log`.
- Successful raw build output: `/tmp/tmp.Yh4tcEm7SZ`.
- Earlier failed dev.103 installer log:
  `/tmp/codetether-review-install-20261126T052705Z.log`.
- Earlier failed raw build output: `/tmp/tmp.7K4oDbRcJW`.
  That attempt stopped at an extra closing delimiter in
  `crates/codetether-review-evidence/src/snapshot/selection_path.rs`;
  the retry followed the source fix. No failure evidence was removed.

The installer reported stale copies at `/usr/local/bin/codetether` and
`/opt/codetether-worker/bin/codetether`. No privileged replacement or service
restart was performed. Existing processes retain their old executable.
Tests, behavioral/concurrency acceptance and live activation remain **not-run**.