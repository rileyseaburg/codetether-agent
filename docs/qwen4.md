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
- **Compact local prompt and tool profile**: Uses the concise local coding
  system prompt and compact initial tool schema set (with `list_tools`
  discovery) to preserve the 32k context window and keep prompt prefill fast.
  Set `CODETETHER_TOOL_PROFILE=full` to advertise all tools upfront.
- **Timeout**: Uses a 600-second streaming HTTP timeout by default (overridable
  via `QWEN4_TIMEOUT` / `CODETETHER_QWEN4_TIMEOUT`).
