# Local Qwen4 (`llama-server`)

Local Qwen4-35B-A3B (`UD-Q4_K_XL` served by `llama-server`, as managed by
`ask-qwen4.sh` / `run-qwen4.sh`) is accessed as provider `qwen4` (with aliases
`qwen4-local`, `qwen4_local`, `local-qwen4`, and `local_qwen4`) through the
shared OpenAI-compatible transport.

## Zero-config local discovery

When a local `llama-server` is listening on `127.0.0.1:58090` (the default port
for `run-qwen4.sh` / `ask-qwen4.sh`) and `CODETETHER_DISABLE_ENV_FALLBACK` is
not set, CodeTether automatically registers `qwen4` without needing an API key,
Vault secret, or environment variable.

To opt out of loopback auto-detection:

```sh
export CODETETHER_QWEN4=0
```

## Configuration

### Environment variables

All environment variables from `ask-qwen4.sh` are honored directly:

```sh
export QWEN4_URL="http://127.0.0.1:58090"   # or CODETETHER_QWEN4_URL / QWEN4_BASE_URL
export QWEN4_MODEL="qwen4-35b"              # or CODETETHER_QWEN4_MODEL
export QWEN4_TIMEOUT="600"                  # or CODETETHER_QWEN4_TIMEOUT (seconds)
export QWEN4_THINKING="1"                   # optional: 1/true or 0/false -> chat_template_kwargs.enable_thinking
```

`QWEN4_API_KEY` / `CODETETHER_QWEN4_API_KEY` is optional and only sent as a
Bearer token when non-empty.

### Application config

```toml
[providers.qwen4]
base_url = "http://127.0.0.1:58090/v1"
```

### Vault

Create `secret/codetether/providers/qwen4` with `base_url` (and optional
`api_key`). Vault entries take precedence over environment registration and
auto-detection.

## URL normalization and health check

`base_url` accepts any of the following forms and normalizes them to `.../v1`:

- `http://127.0.0.1:58090` -> `http://127.0.0.1:58090/v1`
- `http://127.0.0.1:58090/v1` -> `http://127.0.0.1:58090/v1`
- `http://127.0.0.1:58090/health` -> `http://127.0.0.1:58090/v1`
- `http://127.0.0.1:58090/v1/chat/completions` -> `http://127.0.0.1:58090/v1`

Verify server health directly:

```sh
curl -fsS "http://127.0.0.1:58090/health"
```

## Usage

```sh
codetether models --provider qwen4 --json
codetether run --model qwen4/qwen4-35b "Explain Rust ownership briefly."
codetether run --model qwen4/default "Summarize this repository."
```

Or launch the TUI directly against local Qwen4 (auto-starting the server via
`ask-qwen4.sh --start` if available):

```sh
bash scripts/dev/qwen4-tui.sh
```

## Runtime behavior

- **Model discovery**: Queries `GET /v1/models` and reads `data[].meta.n_ctx`
  (`32768` by default) so context budgeting matches the loaded `llama-server`
  instance rather than guessing 128k.
- **Streaming**: Uses the raw-SSE reasoning stream so `reasoning_content`
  deltas, text deltas, incremental `tool_calls`, and `usage` are preserved.
- **Initial prompt size** — A fresh `build` or `default` session with the
  automatic tool profile targets fewer than 1,000 tokens before your message.
  This includes the routing identity, coding instructions, chat template and
  schemas for `read`, `list`, `exec_command`, `apply_patch` and `list_tools`.
  The agent reads project instructions and discovers peers on demand.
  Optional diagnostics and recall skip the first request.
  Use `list_tools` with an exact tool name to retrieve its full schema.
  Setting `CODETETHER_TOOL_PROFILE=full` advertises all tools up front and
  can exceed this target.
- **Timeout**: Uses a 600-second streaming HTTP timeout by default (overridable
  via `QWEN4_TIMEOUT` / `CODETETHER_QWEN4_TIMEOUT`).
- **Local restarts** — When a loopback Qwen4 server refuses a streaming
  connection, CodeTether waits 15 seconds before retrying. If the server
  returns HTTP 503 with `Loading model`, it waits 45 seconds. The existing
  five-retry limit and step deadline still apply. Remote URLs and other
  providers keep their usual retry timing.

## Troubleshooting repeated reloads

If prompt progress resets and the server returns HTTP 503 with `Loading model`,
check the server log just before the reload. For a systemd user service named
`codetether-qwen4`, run `journalctl --user -u codetether-qwen4 --since "1 hour ago"`.

- If the Linux kernel killed `llama-server` under host memory pressure, try
  `--load-mode mmap`. Linux can reclaim file-backed model pages. Reloading
  them from disk can slow down inference.
- If the server reports `CUDA error: out of memory`, check free GPU memory
  during inference with `nvidia-smi -l 1`. A successful health check can
  precede a failed CUDA allocation during prompt processing.

For Qwen4-35B-A3B on a shared 8 GiB RTX 2080 SUPER with the experts in
host RAM, these `llama-server` options keep the full 32,768-token window
and leave room for temporary GPU allocations. Replace the corresponding
options in the launcher or service that starts the model.

```sh
-c 32768 -fa on -ngl 99 -ncmoe 99 --moe-cache-mib 1536 --parallel 1 --load-mode mmap
```

One slot queues overlapping requests. The smaller expert cache can reduce
generation speed. Test with the other GPU applications running.

## Long-running coding sessions

The `build` and `default` agents apply this policy automatically on Qwen4 and its
provider aliases. A fresh greeting uses the short, tool-free path. The chat
agent and other providers keep their own policies.

- Your message, conversation history, live tasks and tool results use the
  normal context budget. Each turn checks the loaded context window, using
  32,768 tokens as the cap and fallback. With the default settings, CodeTether allows
  up to 20,275 estimated input tokens and 8,192 output tokens per request.
  It reserves the remainder for protocol overhead and estimation error.
- The default incremental policy leaves space for more tool results when it
  compacts history. Within the turn it can reuse that selection for up to 16
  appended messages from complete tool rounds. New user input, corrections
  or a changed transcript invalidate the selection. Live goal and command
  updates follow the stable instructions and completed history.
- The model sees active work plus about 4 KiB of pending tasks. The full queue
  stays in the session journal. The automatic tool profile retains up to six
  recently activated schemas and offers `write_stdin` for live commands.
- Streaming requests enable thinking for planning, code reading and recovery.
  Successful searches, command polls and edits normally lead to a shorter
  step. Set `CODETETHER_QWEN4_THINKING` to `1` or `0` to override this.
  The `Local inference usage` log reports cached tokens when the server supplies
  them. Server cache reuse depends on a matching prefix and available capacity.
- On Linux, when available host or cgroup memory falls below 2 GiB,
  CodeTether reduces input and skips optional recall and proactive LSP requests.
  Below 512 MiB it saves the session and stops before dispatching another request.

### Resuming interrupted work

Reopen the same session in the same workspace with the same model and ask it
to continue. CodeTether saves a checkpoint before inference and updates it as
tools finish. On interruption, it prompts the model to check saved results and
current files before retrying. It compares size and modification time for up
to 64 tracked paths and reports a sample of changes. This can miss edits with
identical metadata or changes outside the tracked set. It never recreates old
command handles or automatically replays interrupted commands.
