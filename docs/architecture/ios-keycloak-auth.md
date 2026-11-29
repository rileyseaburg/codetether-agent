# iPhone Chat authentication with existing Keycloak

## Decision and evidence boundary

Use the existing Keycloak organization identity for iPhone Chat. The user
rejected bearer-token provisioning and selected **Existing Keycloak login**.
Do not hide the existing server secret behind a new screen or make the API
anonymous. Protocol credentials must be device-bound, not usable by possession
alone. This document is a design, not an implemented login service.

- **static/local:** source inspection establishes the gaps below.
- **live deployment/Argo (public discovery only):** the public discovery endpoint
  returned the exact issuer below, PKCE `S256`, and DPoP algorithms including
  `ES256`. This is advertised capability, not configured-client enforcement.
- **not-run:** mobile client registration, key-binding conformance, API changes,
  real iPhone login, deployment, and migration. No live authentication
  configuration was changed and no server token was retrieved/copied.

## Source-grounded gaps

| Source | Existing behavior / required change |
| --- | --- |
| [SettingsView.swift](../../ios/Sources/SettingsView.swift) | Shared bearer entry; replace with sign-in, account/device status and sign-out. |
| [ServerClient.swift](../../ios/Sources/ServerClient.swift) | Sends supplied bearer strings; replace with a shared authenticated transport. |
| [TokenStore.swift](../../ios/Sources/TokenStore.swift) and [TokenBootstrap.swift](../../ios/Sources/TokenBootstrap.swift) | Shared-credential storage/bootstrap; never reinterpret the old credential as a user identity. |
| [HTTP middleware](../../crates/codetether-http-auth/src/middleware.rs) | Compares a single configured secret; needs a separate, cryptographically verified mobile identity path. |
| [JWT decoder](../../crates/codetether-http-auth/src/token.rs) | Explicitly does not verify signatures; cannot authenticate OIDC access tokens. |
| [Policy principal](../../crates/codetether-authorization-policy/src/user/mod.rs) | Mobile identities must not enter static-token administrator fallback. |
| [CLI client](../../scripts/keycloak/codetether-cli-client.json) | Vault device-login client with browser flow disabled; do not repurpose it. |
| [Vault login](../vault_oidc.md) | Organization authentication for Vault, not authorization to mobile APIs. |
| [Companion architecture](../companion-server-support.md) | Separate relay and owner/device authorities; Chat REST migration alone is insufficient. |

## Keycloak client and sign-in

Exact existing issuer:
`https://auth.quantum-forge.io/realms/spotlessbinco.com`.
Public metadata inspected at that issuer's
`/.well-known/openid-configuration` endpoint, without credentials.

Use a dedicated **public native client**, proposed ID `codetether-ios`, with
authorization-code flow and mandatory PKCE `S256`. Disable implicit flow,
password/direct grants and service accounts. Do not reuse `vault` or
`codetether-cli`; no client secret or Vault credential belongs in the app.

Use `ASWebAuthenticationSession` for organization login/MFA. Prefer an exact
owned HTTPS Universal Link callback, backed by associated-domain entitlement
and the domain's Apple association file. The final callback URL must be agreed
with the deployment owner and allowlisted exactly, never wildcarded. A private
URI scheme is a separately reviewed alternative, not an automatic fallback.
Validate transaction state, issuer, nonce and callback, and exchange the
one-use code with its original verifier. Do not log codes or full callbacks.

Before login, create a non-exportable P-256 device key in Secure Enclave on
supported phones. Simulator software keys must be explicitly test-only. Use
Keycloak's supported DPoP authorization binding and fresh token-endpoint proofs.
Require DPoP-bound access **and refresh** credentials and verify that behavior
on the installed Keycloak version/client. Reject Bearer token responses and
missing/mismatched `cnf.jkt`; discovery alone does not establish enforcement.
If that contract cannot be configured, block rollout rather than silently
fall back to bearer credentials or invent a custom token-exchange protocol.

Use a dedicated API audience, proposed `codetether-api`, and approved narrow
scopes. Validate the authorized client as well as issuer and audience. Never
use an ID token as API authorization. Group/tenant/role mappings are explicit
server policy: realm membership alone must not grant administrator access.

## API boundary and device enrollment

Use RFC 9449: `Authorization: DPoP <access-token>` plus a `DPoP` proof header.
The credential alone cannot authorize a call without its bound private key.
Preserve HTTPS and redirect rejection. Do not invent a custom signing format.

The API must validate trusted issuer JWKS signatures, an algorithm allowlist,
exact issuer/audience/authorized client, subject, expiry with bounded skew,
and key binding. Embedded key URLs and unsigned decoded claims are not trust
anchors. Proof checks include type/signature, key thumbprint, method `htm`,
URI `htu`, token hash `ath`, freshness, unique `jti` and server nonce policy.
DPoP does not sign request bodies; TLS, input validation and authorization remain
necessary. Use standard URI canonicalization on both client and server.

Enrollment associates `(issuer, subject, key thumbprint)` with a server-owned
device/session record only after verification and an explicit user/tenant
access check. Publish a typed verified principal to downstream authorization;
never use mutable username/email as the durable identity or static-token admin
fallback. Scope session lists, reads, forks, uploads, files, speech and tools to
that principal's ownership, tenant and permissions.

Use bounded, atomic replay protection shared across replicas and durable device
revocation state. Check revocation for each request. Unknown keys permit one
bounded trusted JWKS refresh; unverifiable credentials and unavailable required
replay/revocation state fail closed. Valid cached keys may be used only within
an explicitly bounded cache policy and credential lifetime during IdP outages.

Behind the tunnel, derive the external HTTPS target from a configured origin
and explicitly trusted proxy boundary. Untrusted forwarded host/proto headers
must not control `htu`. Review public discovery/health/callback policy entries
individually; never exempt entire `/api`, `/mobile` or `/companion` prefixes.
Audit decisions using non-secret account/device IDs and bounded reason codes,
not credentials, reusable proofs, signing keys or private chat content.

## Lifecycle and complete app surface

- **First launch:** Sign in to CodeTether, organization login, verified device
  enrollment, then only the user's authorized chats. No server-token field.
- **Return:** recover the device key and device-only Keychain refresh state;
  keep access credentials in memory where practical. No clipboard, iCloud or
  backup syncing of credentials. Restoring without the key requires sign-in.
- **Renewal:** one auth coordinator serializes refresh and atomically stores
  rotated state. Concurrent callers wait for the same refresh. Reuse is denied;
  ambiguous rotation failure never restores an old credential. Locked Keychain
  is a recoverable locked state, not an instruction to erase credentials.
- **Logout:** stop streams/pending work and clear local state; revoke the API
  device session and provider credentials. Browser SSO logout is a separate
  choice. Offline logout is immediate locally, but remote revocation remains
  visibly pending until acknowledged, not falsely reported as successful.
- **Lost phone/key:** independently authenticated account/device management can
  revoke the device across replicas and terminate streams. Re-enrollment uses
  Keycloak; copying an access credential cannot recover the private key.
- **Face ID/app lock:** biometric checks protect local key use, not server-side
  identity by themselves. Select access policy deliberately; no per-request
  biometric prompt loop or silent weakening for background execution.

All transports use the coordinator, including
[AgentSocket.swift](../../ios/Sources/AgentSocket.swift),
[SpeechClient.swift](../../ios/Sources/SpeechClient.swift), image/media reads and
[ScreenHTTP.swift](../../ios/Sources/ScreenHTTP.swift). Authenticate WebSocket
upgrades and SSE with fresh proofs, not query-string credentials; specify the
external HTTPS upgrade target consistently. Bind streams to principals and
terminate them on expiry/revocation. Reconnect with new proofs and current auth.

Retry a nonce challenge only when rejection occurred before handler dispatch.
Do not replay ambiguously accepted mutations; use idempotency/request IDs where
retry is required to avoid duplicate prompts, uploads or tool execution.

Migrate companion owner access through a verified principal or an authenticated
server-side delegation boundary. Preserve separate paired Windows-device
capabilities and owner/session restrictions. Never pass the owner/server secret
to the phone or turn a paired-device token into general API authority. Until a
feature is migrated, mark it unavailable instead of soliciting a legacy token.

## Given/When/Then acceptance and proposed validation

These scenarios are required implementation work, **not-run** in this design.
Use focused Rust tests in the owning crates, Swift tests in `ios/Tests/`, and
full journeys in `ios/UITests/`. Follow repository build limits; native iOS work
uses `ssh mac`, not desktop automation. Fixture tests cannot establish live
Keycloak/API/device behavior.

| ID | Given / When / Then | Proof layer |
| --- | --- | --- |
| K1 | Fresh phone and permitted user / sign in with PKCE / enroll bound device and create/read own chat, without token entry. | Mocked local, then real iPhone/Keycloak/API |
| K2 | Cancelled login, wrong state/issuer/nonce/callback, or reused code / process callback / reject without enrollment or legacy fallback. | Swift + protocol integration |
| K3 | Valid realm user without approved app role/tenant / enroll or call API / deny, never grant admin by default. | API policy integration |
| K4 | Copied credential, wrong key/client/audience/signature or Bearer scheme / REST/SSE/WebSocket call / reject before handler execution. | Cryptographic + transport integration |
| K5 | Same proof concurrently reaches two replicas / verify / at most one dispatch; stale nonce or altered method/URI/hash also rejected. | Shared-store concurrency |
| K6 | Concurrent callers and expired access / renew / one key-bound rotation, atomic state and no duplicate mutations; reuse/lost key requires sign-in. | Swift coordinator + API |
| K7 | Logout, revocation or expiry / active stream and reconnect / terminate and deny; distinguish local logout from pending remote revocation. | End-to-end lifecycle |
| K8 | Another user's session/file ID or tenant / list/read/upload/fork/tool action / enforce ownership on every transport. | API isolation integration |
| K9 | IdP/JWKS/replay-store outage or locked Keychain / auth cannot safely continue / fail closed or use explicitly valid cached state, never shared-token fallback. | Fault injection |
| K10 | Companion owner or paired Windows device / act / preserve distinct scopes; unported features do not ask for a server token. | Companion + iPhone |
| K11 | Forged proxy headers / verify behind tunnel / use only trusted external target and reject spoofing. | Proxy integration |
| K12 | Existing service clients / deploy mobile path / preserve their explicit policy without granting mobile admin or making APIs anonymous. | Compatibility CI + deployment smoke |
| K13 | Logs/backups/app-switcher snapshots / login and renew / no server secret, refresh credential, reusable proof or private key exposed. | Security review + device checks |

## Rollout gates

1. Approve dedicated client, callback, audience and role mappings with the
   deployment owner. Discovery is not authorization to mutate the live realm.
2. Implement/test API proof verification, verified principal mapping, durable
   device/replay state, ownership and trusted-proxy normalization first.
3. Implement the iPhone coordinator and all transports; replace onboarding and
   remove shared-token bootstrap. Explicitly remove old app credentials during
   migration, without rotating the server secret and breaking other clients.
4. Migrate companion owner authentication or visibly disable those features.
5. After separately authorized test-environment configuration/deployment,
   require K1-K13 evidence. Record app build, API commit/image, realm/client and
   test receipt IDs without secrets. No successful build alone proves login.
6. Roll back by disabling new enrollment/app rollout while keeping protected
   service APIs intact. Do not automatically restore token-paste onboarding.

## Delivery boundary

This design does not make the currently installed iPhone app usable with OIDC.
Implementation, mobile client configuration and live login remain not-run.