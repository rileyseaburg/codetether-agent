# Diagnosing a Z.AI turn that produces no answer or tool calls

To inspect a GLM run, set these variables for the invocation in a shell.

```sh
RUST_LOG=warn,codetether_provider_zai=info,codetether_tool_call_parser=debug \
codetether run --model zai/glm-5.4 "Use rg to find the project name in README.md."
```

GLM-5.4 starts with the larger of 16,384 tokens and the session setting.
Other models use `CODETETHER_SESSION_MAX_TOKENS`, which defaults to 8,192.
The model context window bounds each request.

If GLM-5.4 returns only reasoning with a `length` finish, the next prompt-loop
request doubles its output budget. The default sequence is 16,384, 32,768,
then 65,536. Automatic increases stop at 65,536. A larger initial setting is
preserved. Each request reserves room for its output before adding optional
context. The increase ends when the model returns text or a tool call, the
finish reason changes, or the target changes.

To pin a fixed GLM-5.4 budget, set `CODETETHER_GLM_5_4_MAX_TOKENS` to a positive
integer. This setting overrides the session value and disables automatic
increases. The model context window still bounds the request.

Check `Z.AI generation settings` for the encoded `max_tokens`.
Compare it with the provider's `finish_reason` and `completion_tokens`.
A `length` finish on a reasoning-only response indicates that generation reached
a limit before producing visible output. The provider may omit `reasoning_tokens`.
The stream's `reasoning_bytes` measures UTF-8 bytes, so it cannot establish a token count.

| Diagnostic | What happened |
| --- | --- |
| `Z.AI provider error in frame` | The provider sent an error object. |
| `Z.AI SSE decode failure` | A stream frame could not be decoded. The harness rejects the partial response. |
| `Invalid JSON in assembled tool arguments` | The outer response decoded, but a tool's arguments failed JSON parsing. Check `args_len` in bytes, the error category, and the finish reason. An EOF alone does not identify the cause. |
| `Assistant returned only reasoning` | The response had hidden reasoning without a visible answer or tool call. The warning includes the streak and recovery budget. |

The [shared prompt loop](prompt-recovery.md) allows two corrective retries. A shorter step budget can
end the run earlier. The third consecutive reasoning-only response returns
`codetether_prompt_loop::response::ThinkingOnlyExhausted`. A visible response,
tool call, or new goal turn resets the streak.

The error reports tool invocations and distinct paths recorded by successful
structured edits. Synthetic tool errors from malformed arguments do not count
as executions. Shell commands can change files outside this tracking, so check
the workspace diff when determining what changed.

Avoid sharing raw stream captures. Opting into `CODETETHER_ZAI_CAPTURE_DIR`
can expose reasoning, tool arguments, and private workspace content.
