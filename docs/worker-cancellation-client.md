# Worker cancellation client

`codetether_a2a_http::worker::cancellation` parses the native API's
`cancellation_request` field against an independently known task ID, run ID and
resume attempt. Missing/null requests are ignored; mismatched identities and
stale generations are rejected. The resulting request retains no credentials.

`acknowledge` submits only the task, run and cancellation request ID to
`POST /v1/worker/tasks/cancellation-ack`. It uses the existing worker bearer
credential and configured proof signing, requires HTTP 200 and a JSON receipt
with the exact task/run IDs and `status: "cancelled"`, and excludes server
error bodies from diagnostics. The request has a ten-second deadline; receipt
reads are limited to 16 KiB, including responses without a content length.
Empty, malformed, mismatched, non-cancelled, or oversized success responses do
not confirm acknowledgment. Additional receipt fields are permitted. No
dependencies were added.

This helper does not stop execution. The lifecycle caller must first stop the
matching execution and children, prevent further effects, and drain accepted
output. It must not infer termination from a heartbeat error or send an
acknowledgment just because it discovered a request. Wiring discovery into the
execution loop and that stop/drain boundary remains unfinished.

Validation: seven focused cancellation tests passed, including local HTTP
peers checking the exact request, conflict/error-body handling, discovery,
and rejection of invalid success receipts. New Rust files remain under the
50-line code limit. All three cancellation Rustdoc examples passed. Strict
crate Clippy remains blocked by existing diagnostics outside this module
(including doc-comment spacing, needless borrows, and argument counts); it
reported no cancellation-module diagnostics.

Claim responses now retain the optional server-issued `resume_attempt` alongside
`run_id` in the task timeline and shared progress. Changing the run clears the
old generation, and legacy claims leave it unknown rather than assuming zero.
This supplies the independent generation needed by cancellation discovery;
it does not yet connect discovery to execution shutdown or acknowledgment.

`discover` reads authenticated `GET /v1/worker/runs` pages and compares the
matching task with the independently retained run and resume generation. It
encodes cursors as query values, rejects repeated cursors and malformed pages,
bounds each response to 2 MiB and each request to ten seconds, and caps searches
at 1,024 pages. A failed or incomplete search is an error, not evidence that no
cancellation exists. Status/JSON errors exclude response bodies from diagnostics.
Local HTTP tests cover later-page discovery, bearer credentials, stale claims,
repeated pages, missing cursors, and rejected or malformed responses.

Remaining shutdown work must distinguish requesting process termination from
observing it. The session control currently drops the execution future on
cancellation; the process-tree guard sends a kill signal on drop but does not
wait for descendants. Neither operation alone proves the stop condition needed
by `acknowledge`.

The process-tree crate now exposes Unix `Guard::terminate_and_wait`. It checks
that the supplied child matches the guard and has its own configured process
group, sends termination, reaps the child and waits for the group to disappear.
Signal/probe/wait failures and timeout remain errors; only confirmed disappearance
disarms the guard. This is not wired into worker acknowledgment yet and does not
cover descendants that deliberately escape the group or non-Unix platforms.
The worker still needs a containment and cleanup boundary encompassing every
owned execution before acknowledging cancellation.
