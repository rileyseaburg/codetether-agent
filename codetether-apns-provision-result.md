# CodeTether iOS APNs provisioning result

Evidence timestamp: 2026-11-22T22:03:37Z.
Provenance: direct tool observations in session `95e7788c-33ce-4d38-b139-83a4ce23ac29`. Retrieved excerpts corroborate the same session; they do not expand authorization.

## Outcome: partial; credential issuance blocked

- **Live Apple platform evidence:** Created Push Notifications capability for `run.codetether.ios`, team `J9YRM3U37D`.
- **Blocked / not-run:** Issuance of a new dedicated APNs credential. No APNs key or certificate was created; there is no new credential identifier.
- **Blocked / not-run:** Storage at `secret/codetether/apns`. No Vault write or CAS operation was attempted because there is no issued credential to store. The eventual KV v2 write must use CAS `0` (create only).
- **Blocked:** Requested report destination `/tmp/codetether-apns-provision-result.md`. Command and write tools rejected `/tmp` writes with `TEMP_DIR_WRITE_BLOCKED`. This workspace file retains the nonsecret report; the requested `/tmp` report has not been written.

## Created and read back

**Live Apple platform evidence:**

| Item | Nonsecret identifier |
| --- | --- |
| App name | CodeTether iOS |
| Bundle identifier | `run.codetether.ios` |
| Bundle resource ID | `PQ9Z4R9CUL` |
| Team seed | `J9YRM3U37D` |
| Newly created capability | `PQ9Z4R9CUL_PUSH_NOTIFICATIONS` |
| Capability type | `PUSH_NOTIFICATIONS` |

Before the change, GET `/v1/bundleIds/PQ9Z4R9CUL/bundleIdCapabilities` returned only `IN_APP_PURCHASE`. POST `/v1/bundleIdCapabilities` created `PUSH_NOTIFICATIONS`. Two subsequent GETs returned both capabilities without Apple API errors. The existing in-app purchase capability remains present. No profile update or regeneration was requested.

**Static/local:** `ios/project.yml` specifies `PRODUCT_BUNDLE_IDENTIFIER: run.codetether.ios` and `DEVELOPMENT_TEAM: J9YRM3U37D`. The older A2AMonitor app was not used.

## Access evidence and blocker

**Live Apple platform evidence:** Existing App Store Connect key ID `79P599J7R5`, read securely from `secret/codetether/ios-api-key`, authenticated the bundle query and capability creation. This key was neither altered nor repurposed as an APNs credential.

**Live Apple platform evidence:** A read-only request to `https://developer.apple.com/services-account/v1/certificates?limit=1` with that bearer returned HTTP `401`. A read-only App Store Connect request filtering certificates by `APPLE_PUSH_SERVICES` returned HTTP `400`, code `PARAMETER_ERROR.INVALID`. Apple's published CertificateType documentation does not list APNs certificate types. These observations concern the available API access, not every conceivable provisioning route.

**Static/local on the authorized Mac:**

- Xcode's `DVTDeveloperAccountManagerAppleIDLists` had an empty `IDE.Identifiers.Prod` list.
- The SSH user's Chrome cookie database contained Apple Developer session-cookie metadata; cookie values were not printed. Session validity and team authorization remain unknown.
- The login Keychain unlocked using the authorized `secret/codetether/mac-mini` password, transmitted over SSH stdin and never printed.
- Reading Chrome Safe Storage subsequently failed with native exit status `36`. The helper stopped before decrypting session cookies or making a portal-session request.
- Browser AppleScript access failed with error `-10810`.
- The SSH account had no accessible GUI launchd domain. The running Chrome process belonged to another macOS user, whose session was not used.

**Typed blocker:** `APPLE_PROVISIONING_SESSION_UNAVAILABLE` for the authorized SSH account. Issuance requires accessible authenticated Apple Developer provisioning access permitted to create APNs credentials for team `J9YRM3U37D`, such as the authorized account's logged-in GUI/browser session. No login/2FA message was initiated; access controls were not bypassed.

## Vault handling

**Live Vault evidence:** Field names and version metadata were inspected for the four user-designated secrets. The `secret/codetether` path listing had no `apns` entry at inspection time. Vault reported create/read/update permissions on `secret/data/codetether/apns`; Vault write permission is not the observed issuance blocker. A listing does not reserve the path against concurrent creation, so CAS `0` remains mandatory.

No secret payload, password, cookie value, private key or bearer token was printed. No substitute or reused credential was stored at the requested path.

## Preservation and integration prerequisites

**Static/local operation record:** Spotless APNs credentials and device registrations were neither used nor altered. No existing credential or profile was revoked, overwritten or regenerated. No device-registration endpoint was called. No notification or message was sent to a person. No Python, tests, builds or recursive CodeTether process ran. Unrelated repository work was preserved.

**Static/local:** Searching the current `ios/` tree found no `aps-environment`, `registerForRemoteNotifications`, `UNUserNotificationCenter` or `remote-notification` references. Apple-side capability activation alone does not add app entitlements or client registration. Later integration needs the appropriate signed push entitlement/provisioning, client permission/registration handling and server configuration. This task leaves those integration areas and existing profiles unchanged.

**Not-run:** APNs connection/delivery checks, app builds/tests and notification delivery. No delivery claim is made.

## Retained nonsecret artifacts

Workspace root: `/home/riley/A2A-Server-MCP/codetether-agent/`.

- `codetether-apns-provision-result.md`: this report.
- `codetether-apns-enable-push.json`: exact capability-create body.
- `codetether-apns-api-access.mjs`: read-only API-access probe; credentials remain in memory.
- `codetether-apple-session-inspect.mjs`: cookie metadata inspection; no values emitted.
- `codetether-apns-portal.mjs`: session-access helper; stopped at the Keychain read failure before portal issuance.

The two Mac inspection helpers also remain under the SSH user's home directory with the same filenames. They contain no embedded credentials. No secret-bearing artifact was created by this task.
