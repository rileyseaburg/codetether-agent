//! Shared, copyable provider-login guidance.
pub(crate) use codetether_models_cli::setup::WORKFLOW;

pub(crate) const IDENTITY: &str = r#"Unified customer identity (public settings, never credentials):
Guided setup (recommended): codetether vault identity setup
Answers are prefilled from public local settings and known socket paths.
Review the questions, confirm TOML creation, then optionally authenticate/save.
Existing login is preserved if authentication fails. No network scanning or
automatic server-trust changes. Use --no-browser to avoid opening a browser.

Offline template workflow:
  0. codetether vault identity init --method device
     Edit the generated customer-identity.toml with your organization's settings.
  1. codetether vault identity set --file customer-identity.toml
  2. codetether vault identity show
  3. codetether vault login
  4. codetether vault status

Generation defaults to device; choose --method oidc or --method spiffe instead.
Use --file PATH.toml for a custom filename. Existing files are never overwritten.
Generation is offline: it does not import settings or change the saved profile.

Bare 'vault login' reuses the saved method. Use 'vault login --no-browser'
to show interactive login instructions without opening a local browser.
Explicit 'vault login token|oidc|device|spiffe' commands still work.

Declaration: top-level address and [auth] with method:
  device: Your IdP's exact OIDC issuer, public client_id, Vault mount and role.
          The public client must support device authorization.
  oidc:   Vault mount and role; the IdP is configured in Vault, not this file.
          Requires the HashiCorp vault CLI for browser OIDC.
  spiffe: [auth.settings] role, mount, audience, trust_domain, spiffe_id;
          [auth.settings.source] kind (socket or svid_file) and absolute path.
          Use the enrolled identity; paths are not unix:// URIs or shell variables.

Example customer-identity.toml (device authorization):
  address = "https://vault.customer.example"
  [auth]
  method = "device"
  issuer = "https://login.customer.example/realms/customer"
  client_id = "codetether-cli"
  mount = "customer-jwt"
  role = "codetether-device"

Import accepts local TOML (.toml) or JSON, up to 64 KiB, and clears old credentials.
Invalid imports preserve the profile. Tokens, client secrets and unknown fields
are rejected. Import only saves settings; it does not authenticate or enroll.
Re-import after editing the file. 'identity show' never prints a stored token.
OIDC/device background use never opens a browser: run 'vault login' again when
needed. Verified SPIFFE profiles obtain fresh short-lived credentials instead.
'vault logout' or changing 'vault url' clears credentials and the declaration.
Explicit workload environment authentication or CODETETHER_VAULT_SOURCE=env
bypasses saved profiles at runtime; importing does not change your environment.

Declaring an issuer does not make Vault trust it. A Vault administrator must
configure issuer/signing keys, audiences, role bindings and policies separately.
Import never changes the IdP, Vault deployment or SPIFFE trust domain.
Local SPIRE workload agent: use 'codetether vault spiffe doctor' (read-only
diagnostics) or 'codetether vault spiffe setup' (guided walkthrough to start,
recover after reboot, or enable systemd --user auto-start; no script needed).
Full examples for all three methods: docs/customer_identity.md
"#;

pub(crate) const SPIFFE: &str = r#"Local SPIRE Workload API inspection, diagnostics, and guided setup:
  codetether vault spiffe          Inspect live SPIRE identity and server bundle sync (JSON)
  codetether vault spiffe doctor   Read-only check of socket, spire-agent, kubectl, port-forward, and Vault profile
  codetether vault spiffe setup    Interactive walkthrough to start/recover the local SPIRE agent (no separate script needed)

Default socket discovery order (when --socket / SPIFFE_ENDPOINT_SOCKET is omitted):
  1. /spiffe-workload-api/spire-agent.sock
  2. /tmp/spire-agent/public/spire-agent.sock
  3. /run/spire/sockets/agent.sock
  4. $HOME/.local/state/codetether/spire-federated/agent.sock

Common recovery (for example after a host reboot):
  If 'vault spiffe' or 'vault status' fails with 'Connection refused' on an existing
  agent.sock, the socket is stale because the local spire-agent is not running.
  Run 'codetether vault spiffe setup' to walk through bundle sync, port-forward,
  agent startup (in-memory join token over stdin, never argv or disk), and optional
  systemd --user persistence across reboots. Use '--yes' for non-interactive recovery.

Docs: docs/vault_spiffe.md
"#;
