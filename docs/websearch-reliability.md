# Web search reliability

Automatic search tries configured API backends first — self-hosted SearXNG
(`CODETETHER_SEARXNG_URL`), then Brave Search API (loaded from HashiCorp Vault
first, with local env var fallback unless `CODETETHER_DISABLE_ENV_FALLBACK=1`)
— followed by DuckDuckGo HTML and Bing HTML.

## Backends and configuration

- **SearXNG**: Set `CODETETHER_SEARXNG_URL` to a reachable SearXNG base URL
  with JSON output enabled (`search.formats: [html, json]`), or store
  `base_url` in Vault at `secret/codetether/searxng`. When unset, CodeTether
  automatically probes the local network (cached for 5 minutes on hit / 60s on
  miss):
  - mDNS / DNS-SD (`_searxng._tcp.local.` or `_http._tcp.local.` entries named
    `searxng` or tagged `service=searxng`)
  - `CODETETHER_SEARXNG_DISCOVERY_URLS` (optional comma-separated LAN URLs)
  - In-cluster Kubernetes DNS (`http://searxng.searxng.svc.cluster.local:8080`
    when `KUBERNETES_SERVICE_HOST` is set)
  - Local/LAN hostnames (`127.0.0.1:8080`, `127.0.0.1:8888`,
    `searxng.local:8080`, `searxng.local`, `searxng:8080`, `searxng`)
  - Each candidate is verified via `GET /config` to confirm it is SearXNG with
    JSON output enabled. Set `CODETETHER_SEARXNG_AUTODETECT=0` to disable probing.
- **Brave Search API**: Store the key in HashiCorp Vault at
  `secret/codetether/brave-search` (API path `/v1/secret/data/codetether/brave-search`,
  e.g. `vault kv put -mount="secret" "codetether/brave-search" api_key=...`).
  Legacy provider paths (`codetether/providers/brave-search` and
  `codetether/providers/brave`) are also checked as fallback. For local
  development when `CODETETHER_DISABLE_ENV_FALLBACK` is not set to `1`/`true`,
  `CODETETHER_BRAVE_API_KEY`, `BRAVE_API_KEY`, or `BRAVE_SEARCH_API_KEY` are
  checked as fallback. Optionally override the API origin via Vault `base_url`
  or `CODETETHER_BRAVE_API_URL` (defaults to `https://api.search.brave.com`).
  - `brave` uses Brave Web Search (`/res/v1/web/search`) and participates in
    `auto` fallback when a key is configured.
  - `brave-llm-context` uses Brave LLM Context (`/res/v1/llm/context`) to return
    pre-extracted page passages for AI agents without separate scraping.
- **Backend selection**: Use `CODETETHER_WEBSEARCH_BACKEND=auto` (default) to
  retain fallback; explicit `searxng`, `brave`, `brave-llm-context`,
  `duckduckgo`/`ddg`, or `bing` selections (via `CODETETHER_WEBSEARCH_BACKEND`
  or the tool's optional `backend` parameter) intentionally disable fallback.

## Quality and failure semantics

HTTP 200 and successful parsing are insufficient evidence of useful results.
A lexical sanity check filters results using query terms in titles, snippets,
and URLs. If none survive, `WEBSEARCH_UNRELATED_RESULTS` triggers fallback.
Every backend attempt remains in the evidence receipt; rejected results are not
published as sources. Exhausted backends return failure, not a fabricated answer.

This heuristic is not semantic ranking or geographic verification. It can reject
paraphrases and accept wrong-location results sharing enough terms. Legitimate
empty results retain successful-empty semantics. Public HTML engines can
challenge or throttle requests. SearXNG also depends on its upstream engines:
configuration alone is not proof of availability.

## Verification

From the Rust workspace, run `cargo test -p codetether-websearch`. To contact real
engines without exercising the running Chat service:

```sh
CODETETHER_WEBSEARCH_BACKEND=auto cargo run -q -p codetether-websearch \
  --example live_search -- 'Rockwall TX best restaurants dinner'
```

To exercise Brave Search API directly:

```sh
BRAVE_API_KEY=... CODETETHER_WEBSEARCH_BACKEND=brave \
  cargo run -q -p codetether-websearch --example live_search -- 'Rust async traits'

BRAVE_API_KEY=... CODETETHER_WEBSEARCH_BACKEND=brave-llm-context \
  cargo run -q -p codetether-websearch --example live_search -- 'Rust async traits'
```

Inspect `success`, backend HTTP statuses/outcomes, and actual source URLs across
multiple queries and repeated requests before claiming availability. Backend
activation is a separate rebuild/restart step.

Evidence: `artifacts/chat-websearch-reliability/`. `final-live-wylie.txt` records
