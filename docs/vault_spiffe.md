# SPIFFE Vault Authentication and SPIRE Synchronization

CodeTether exchanges short-lived SPIFFE JWT-SVIDs minted by the SPIRE server
(`SpiffeWorkloadAPI`) against HashiCorp Vault's `spiffe` auth
mount (`auth/spiffe/login`) to obtain renewable Vault client tokens.

For one persistent declaration shared by SPIFFE, browser OIDC, and device OIDC,
see [Customer identity configuration](customer_identity.md).

## Native saved SPIFFE login (no wrapper required)

With a binary containing native SPIFFE profile support, enroll once:

```sh
codetether vault login spiffe --role codetether-agent
codetether vault status
codetether models --provider openai-codex --json
codetether tui --no-a2a
```

Use `--socket unix:///path/to/agent.sock` for a non-default socket. Enrollment
verifies the Vault token's least-privilege policy before saving the source, role,
auth mount, audience, and observed trust-domain/identity pins. It does not save
the short-lived token. Later processes exchange a fresh SVID automatically and
retain SPIFFE recovery when Vault rejects an expired token. A missing source or
pin mismatch fails without falling back to an old saved token.

Existing token-only profiles must enroll again once. Explicit workload environment
settings or `CODETETHER_VAULT_SOURCE=env` still override saved profiles. Logout,
changing the Vault URL, or logging in with another method clears the saved SPIFFE
selection. `vault status` verifies saved SPIFFE access; it never prints tokens.

## Wrapper fallback for older binaries

Use the TetherScript-backed launcher for every CodeTether command that needs Vault:

```sh
bash scripts/spiffe/with-vault-tether.sh models --provider openai-codex --json
bash scripts/spiffe/with-vault-tether.sh tui --yolo --no-a2a
```

From another repository, use the absolute path to `scripts/spiffe/with-vault-tether.sh`.
It preserves your working directory and command arguments. Replace `codetether`
at the beginning of an OAuth login command with this launcher; then complete a
fresh OAuth flow normally. Never pass tokens or authorization codes in arguments.

`with-vault.tether` owns environment selection, SPIRE inspection, identity/bundle
validation, strict pin checks, and launch-plan construction. It runs through the
installed **standalone** TetherScript CLI, not the embedded plugin runtime.
The small Bash shim only bootstraps the interpreter, decodes the JSON argv without
`eval`, and uses `exec` to preserve stdin, TTYs, exit status, and signals. The current
TetherScript `process_run` captures output, so it cannot directly host the TUI.
Requirements: Bash, TetherScript, jq, and CodeTether on PATH (override with
`TETHERSCRIPT_BIN` / `CODETETHER_BIN`). The trusted local policy runs with
`--access-mode full` for subprocess inspection. The earlier `with-vault.sh` remains
available as a Bash-only fallback. No rebuild of CodeTether is needed.

The launcher bypasses saved logins, clears stale token overrides, inspects the
enrolled local SPIRE socket, and pins the resulting identity for the launched
process. It does not export settings into the parent shell or change deployments.
Without an explicit domain pin it uses the verified local identity and warns if
the enrolled domain differs from the desired `codetether.run` namespace. After
migration, set `VAULT_SPIFFE_TRUST_DOMAIN=codetether.run` to require that domain;
a mismatch fails rather than silently weakening the pin. Run `--help` for socket,
role, audience, Vault-address, and executable overrides.

This is for CodeTether's Vault access, not the standalone HashiCorp `vault` CLI.
`vault spiffe` only inspects SPIRE, and `vault status` in workload mode only reports
the selected method. Use a command that actually loads Vault-backed providers to
test access. No short-lived Vault token is persisted by the launcher.

## Runtime Workload Configuration

Set these environment variables for unattended SPIRE-native workers or pods:

```sh
export VAULT_ADDR='http://vault.vault.svc.cluster.local:8200' # or https://vault.spotlessbinco.com
export VAULT_AUTH_METHOD=spiffe
export VAULT_AUTH_MOUNT=spiffe
export VAULT_SPIFFE_ROLE=codetether-harvester   # or VAULT_ROLE
export VAULT_SPIFFE_AUDIENCE=vault
export SPIFFE_TRUST_DOMAIN=codetether.io
export SPIFFE_ENDPOINT_SOCKET='unix:///spiffe-workload-api/spire-agent.sock'
```

When `spiffe-helper` maintains a rotated JWT-SVID file instead of exposing the
Unix domain socket directly, set `VAULT_SPIFFE_SVID_FILE=/svid/jwt_svid.token`.

## How SPIRE Synchronization Works

1. On startup (and on `403` / rejected token recovery), `SecretsManager` queries
   the local `spire-agent` over `SPIFFE_ENDPOINT_SOCKET` with the required
   `workload.spiffe.io: true` header:
   - `FetchJWTSVID` requests a fresh JWT-SVID with audience `vault`.
   - `FetchJWTBundles` retrieves the live JWKS trust bundle synchronized from
     `spire-server` and verifies that both the workload trust domain and SVID
     signing `kid` belong to the active SPIRE server bundle.
2. The validated JWT-SVID is exchanged at `/v1/auth/<mount>/login` (`{"role", "jwt"}`),
   returning a short-lived Vault `client_token`.
3. Renewable leases are maintained by the shared lease monitor, and the attested
   `spiffe://` workload ID is bound into `codetether_provenance::runtime_spiffe_id()`.
4. Raw JWT-SVIDs, Vault tokens, and authentication error bodies are never logged
   or echoed in errors.

## CLI Usage

Inspect live SPIRE Workload API identity and bundle synchronization (no secrets printed):

```sh
codetether vault spiffe --socket unix:///spiffe-workload-api/spire-agent.sock --trust-domain codetether.io
```

Diagnose a missing or stale local SPIRE socket (read-only; checks socket state,
`spire-agent` binary, `kubectl`, port-forward, `systemd --user`, and saved Vault profile):

```sh
codetether vault spiffe doctor
codetether vault spiffe doctor --json
```

Walk through starting, recovering (e.g. after a reboot), or enrolling the local
SPIRE workload agent without needing an external shell script:

```sh
codetether vault spiffe setup
```

`vault spiffe setup` confirms detected defaults, syncs `bundle.pem` and writes
`agent.conf`, checks/registers the host workload entry, starts `kubectl port-forward`
and `spire-agent` (passing short-lived join tokens strictly in memory over stdin,
never argv or disk), optionally installs/enables `systemd --user` units so the agent
survives reboots, and verifies live SPIRE + Vault SPIFFE status. Pass `--yes` (and
optionally `--systemd`) for non-interactive recovery.

Save a validated app-scoped Vault profile from an enrolled SPIRE host:

```sh
codetether vault login spiffe --role codetether-worker --trust-domain codetether.io
```