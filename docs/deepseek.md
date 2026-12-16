# DeepSeek streaming

The DeepSeek adapter requests server-sent events for each chat completion.
`Provider::complete_stream` delivers reasoning, text and tool arguments as
they arrive. `Provider::complete` collects the same stream when the caller
needs a single response. Custom DeepSeek endpoints must support streaming.

CodeTether matches tool argument fragments by index. The first fragment
supplies the call ID and function name. A finish reason can arrive before
the usage frame, so the adapter waits for `[DONE]` before accepting the
response. A disconnect before that marker leaves the turn incomplete.

## Resuming an interrupted session

DeepSeek requires one tool reply per call immediately after the assistant
message that requested it. CodeTether pairs results by ID when preparing
each request, including failed results and results received after a user
message. If a result is missing, the reply records that its outcome is
unknown. This changes only the outgoing request. It leaves the saved
conversation intact and does not run the tool again.

An `insufficient_balance_error` is a separate account error. Retrying
the same tool call cannot resolve it.

## Verification

Run the offline decoder, history and documentation tests with
`cargo test --locked -p codetether-provider-deepseek`.

The optional live tests use the Vault CLI to read the `api_key` field from
`secret/codetether/providers/deepseek`. They make billable requests to
`https://api.deepseek.com/v1` with synthetic messages and a simulated lookup.
They exercise tool calls, answer streaming, usage and interrupted history on
V4 Pro and V4 Flash.

```sh
cargo test --locked -p codetether-provider-deepseek --test live -- --ignored
```
