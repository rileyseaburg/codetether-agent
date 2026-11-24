# Worker cancellation client

`codetether_a2a_http::worker::cancellation` parses the native API's
`cancellation_request` field against an independently known task ID, run ID and
resume attempt. Missing/null requests are ignored; mismatched identities and
stale generations are rejected. The resulting request retains no credentials.

`acknowledge` submits only the task, run and cancellation request ID to
`POST /v1/worker/tasks/cancellation-ack`. It uses the existing worker bearer
credential and configured proof signing, requires HTTP 200, and excludes server
error bodies from diagnostics. No dependencies were added.

This helper does not stop execution. The lifecycle caller must first stop the
matching execution and children, prevent further effects, and drain accepted
output. It must not infer termination from a heartbeat error or send an
acknowledgment just because it discovered a request. Wiring discovery into the
execution loop and that stop/drain boundary remains unfinished.

Validation: three focused cancellation tests passed, including a local HTTP
peer checking the exact request and conflict/error-body handling. Both public
Rustdoc examples passed. New Rust files remain under the 50-line code limit.

Claim responses now retain the optional server-issued `resume_attempt` alongside
`run_id` in the task timeline and shared progress. Changing the run clears the
old generation, and legacy claims leave it unknown rather than assuming zero.
This supplies the independent generation needed by cancellation discovery;
it does not yet connect discovery to execution shutdown or acknowledgment.
