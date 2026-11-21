# SPIFFE Vault Authentication and SPIRE Synchronization

CodeTether exchanges short-lived SPIFFE JWT-SVIDs minted by the SPIRE server
(`spiffe.workload.SpiffeWorkloadAPI`) against HashiCorp Vault's `spiffe` auth
mount (`auth/spiffe/login`) to obtain renewable Vault client tokens.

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

Save a validated app-scoped Vault profile from an enrolled SPIRE host:

```sh
codetether vault login spiffe --role codetether-worker --trust-domain codetether.io
```
