# Prompt recovery across providers

CodeTether applies recovery to normalized responses in the shared prompt loop.
The provider supplies content blocks, usage and a finish reason. The loop owns
the retry budget for every model.

| Observation | What the harness does |
| --- | --- |
| Reasoning without visible text or calls | Requests a visible answer or a complete tool call. The third consecutive occurrence returns `ThinkingOnlyExhausted`. |
| Broken tool arguments | Records the assistant call before its failure result. Valid calls in the same response can execute once. If every call failed parsing, a developer message asks for smaller calls. |
| Text clipped by an output limit | Requests one shorter replacement. A second clipped answer before progress fails the turn. Streaming clients may already have seen preview text. |
| Explicit provider error or content filter | Stops before executing tools or requesting more reasoning. |
| Repeated failures or identical results | Returns `NoProgress` after 15 continuing steps without fresh evidence, even when failure types alternate. A smaller explicit step budget can stop the run earlier. |
| An open stream that keeps sending heartbeats | Applies the same wall-clock limit as a buffered request. `CODETETHER_STEP_TIMEOUT_SECS` defaults to 300 and covers stream restarts within that dispatch. |

A successful new tool input and output pair, a newly tracked edited path, or
human input resets the inactivity count. Successful waits pause the count.
Malformed tool calls and synthetic errors contribute no successful executions.
Recovery messages keep their developer role so they cannot replace user intent.

For build requests, a successful tool result can establish that an investigation
ran. For recognized edit instructions naming workspace files, the guard also
checks for a change in existence, modification time, or size of at least one
candidate path. This is a heuristic. Review the actual diff to assess the edit.

## Troubleshooting

For [Z.AI GLM-5.4](zai.md), consecutive reasoning-only responses with a
`length` finish increase the next output budget within the same two retries.
Use `CODETETHER_GLM_5_4_MAX_TOKENS` to pin the budget.

Enable `RUST_LOG=warn,codetether_prompt_loop=debug,codetether_tool_call_parser=debug`
to correlate request budgets with finish reasons, usage and argument lengths.
A missing usage field can yield a zero count. A provider adapter can further
limit the budget when encoding a request.

## Adapter contract

- Keep reasoning in `ContentPart::Thinking`. Opt into
  `Provider::supports_reasoning_replay` only if the adapter can encode a
  reasoning-only assistant message without exposing it as text.
- Retain call IDs across argument deltas. Report a known
  `StreamChunk::FinishReason` before `StreamChunk::Done`, including when the
  last choice has no text. A missing stop reason cannot establish truncation.
- Report transport and decoding errors through `StreamChunk::Error`. Partial
  frames must never turn into executable tool calls.
