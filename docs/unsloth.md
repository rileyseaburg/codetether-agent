# Remote Unsloth Studio LLM

Remote Unsloth Studio instances are accessed as provider `unsloth` (with routing
and configuration aliases `unsloth-studio`, `remote-llm`, and `remote_llm`)
through the shared OpenAI-compatible transport.

## Configuration and credentials

No remote host or API key is hardcoded in source. Configure both `api_key` and
`base_url` via Vault, application config, or environment variables.

### Vault (recommended)

Create the Vault secret at `secret/codetether/providers/unsloth` (subject to
your configured mount and provider prefix) with:

- `api_key`: Bearer token issued by your Unsloth Studio server.
- `base_url`: Base URL of your Unsloth Studio server (for example
  `https://<your-host>.ts.net/v1` or `https://<your-host>.ts.net`).

Never commit or paste real API keys or private tailnet credentials into source,
logs, or command-line arguments.

### Environment variables (local development)

When Vault has not registered `unsloth` and `CODETETHER_DISABLE_ENV_FALLBACK` is
not set:

```sh
export UNSLOTH_BASE_URL="https://<your-host>.ts.net/v1"
export UNSLOTH_API_KEY="sk-unsloth-..."
```

`CODETETHER_UNSLOTH_BASE_URL` / `CODETETHER_UNSLOTH_API_KEY` and
`REMOTE_LLM_BASE_URL` / `REMOTE_LLM_API_KEY` are also accepted as fallbacks.
Vault-loaded credentials always take precedence over environment registration.

### Application config

```toml
[providers.unsloth]
base_url = "https://<your-host>.ts.net/v1"
api_key = "sk-unsloth-..."
```

Keep any credential-bearing config file private and outside version control.

## URL normalization and health check

`base_url` accepts any of the following forms and normalizes them to the
OpenAI-compatible `/v1` API root:

- `https://<your-host>.ts.net` -> `https://<your-host>.ts.net/v1`
- `https://<your-host>.ts.net/v1` -> `https://<your-host>.ts.net/v1`
- `https://<your-host>.ts.net/v1/chat/completions` -> `https://<your-host>.ts.net/v1`
- `https://<your-host>.ts.net/api/health` -> `https://<your-host>.ts.net/v1`
- `https://<your-host>.ts.net/p/<run>/v1` -> `https://<your-host>.ts.net/p/<run>/v1`

You can verify server reachability independently via the unauthenticated health
endpoint:

```sh
curl -fsS "https://<your-host>.ts.net/api/health"
```

## Models and inference

```sh
codetether models --provider unsloth --json
codetether run --model unsloth/default "Explain Rust ownership briefly."
codetether run --model remote-llm/<model-id> "Explain Rust ownership briefly."
```

- **Model discovery**: Queries authenticated `GET /v1/models` and lists all
  returned models with `loaded: true` entries prioritized first (preserving
  server order within loaded and unloaded groups).
- **Streaming**: Uses the raw SSE reasoning stream so `reasoning_content` /
  `reasoning` deltas, text deltas, incremental `tool_calls`, and usage are all
  preserved.
- **Timeout**: Streaming requests use a 600-second HTTP timeout to accommodate
  cold remote prefill and large prompts.
- **Request fields**: Sends `max_completion_tokens` and `stop` sequences in both
  streaming and non-streaming chat completions.
