# Customer identity configuration

Customers can declare their own Vault and identity settings in one **non-secret**
JSON or TOML file. The same commands work for OIDC device authorization, browser
OIDC through Vault, and SPIFFE workloads:

## Guided setup (recommended)

Run `codetether vault identity setup` in a terminal. It asks for your Vault URL,
authentication method, and that method's settings; you do not have to write TOML.
Public saved settings, environment values, and known local SPIRE socket paths
provide editable suggestions. It does not scan the network or infer issuer trust
from a hostname. For SPIFFE, you may explicitly allow inspection of the selected
local source to discover its enrolled identity; existing pins are enforced.
An enrolled `codetether.io` identity is not silently changed to `codetether.run`.

The trust domain is the authority in the enrolled SPIFFE ID, not the Vault URL
or your website domain. For example, `spiffe://codetether.io/dev/hosts/host/agent`
requires `codetether.io`. After inspection, inconsistent domain or ID answers
are explained and re-prompted. To use `codetether.run` instead, cancel and obtain
that enrollment and its corresponding source from your administrator; editing
the answers cannot migrate an identity. Invalid mounts and administrator role
names (`admin`, `root`, `superadmin`) are also re-prompted. Supply an existing
least-privileged workload role, not an example guessed from this guide.
If setup stops before saving a verified login, the startup setup notice remains
expected. Source inspection and `bundle_synced=true` do not prove Vault access.

Review the generated configuration and confirm creation of `customer-identity.toml`.
Then choose whether to authenticate and save it as your CodeTether configuration.
A successful login needs no separate import. Declining login leaves your current
profile unchanged; a failed login also preserves it and retains the generated file.
Every confirmation defaults to **no**. Existing files are never overwritten.
Use `--file another-name.toml` for a different filename and `--no-browser` to avoid
opening a browser. The parent directory must exist. No tokens or client secrets
belong in answers or the generated file. SPIRE enrollment and Vault's issuer,
role and policy trust must already be configured by your administrator.

Guided setup requires terminal stdin/stderr. For automation, use the offline
template and explicit import commands below. Older binaries need an update to
recognize `identity setup`.

## Offline workflow

```sh
codetether vault identity init --method device
# Edit customer-identity.toml to replace the example values before importing.
codetether vault identity set --file customer-identity.toml
codetether vault identity show
codetether vault login
codetether vault status
```

For interactive login without opening a local browser, use
`codetether vault login --no-browser`. The commands require a binary containing
the unified identity feature; older binaries do not recognize `vault identity`.

## Generate the file (no manual schema setup)

`codetether vault identity init` creates a commented **customer-identity.toml**
in the current directory. The default method is `device`. Choose the template
that matches your organization's existing authentication setup:

```sh
codetether vault identity init --method device --file customer-device.toml
codetether vault identity init --method oidc --file customer-oidc.toml
codetether vault identity init --method spiffe --file customer-spiffe.toml
codetether vault identity init --help
```

The output filename must end in `.toml`; its parent directory must exist.
Existing files are **never overwritten**. Generation is offline, does not read
credentials, and does not change your saved profile. All values are examples:
replace the Vault address, method settings, and (for SPIFFE) enrolled identity
and absolute source path before importing. Do not put secrets in the file.

Import the filename you generated with
`codetether vault identity set --file customer-device.toml`, then run
`codetether vault login`. The file is not loaded automatically: re-import after
editing it. Generating or importing a declaration does not configure your IdP,
enroll a SPIFFE identity, or make Vault trust it; your administrator must
configure that trust separately. Older binaries may support `identity set` but
require an update before recognizing `identity init`.

## Startup setup guidance

When no saved identity method is selected, or only a token is saved, interactive
`codetether run` (default text format) and `codetether auth` print a setup preface
to stderr. All three standard streams must be terminals. The TUI displays the
same guidance as a system message after loading the session. The preface explains
that this version **supports** SPIFFE for renewable Vault access and shows the
guided `codetether vault identity setup` command above.

SPIFFE is optional: a saved OIDC/device identity or an explicit workload-auth
selection suppresses the suggestion. An imported SPIFFE declaration that has not
yet been verified instead prompts `codetether vault login`; a verified saved SPIFFE
profile suppresses it. These checks inspect configuration, not live authentication
health. Unreadable profiles suppress the suggestion rather than guessing a method.
`CODETETHER_VAULT_SOURCE=env` makes the check ignore saved profiles.

The preface itself does not run the wizard, write files, authenticate, enroll a
workload, or change your organization's trust domain. Run the displayed setup
command in your shell. JSON/JSONL output, redirected CLI streams,
credential helpers and service commands do not receive the preface. Set
`CODETETHER_HIDE_IDENTITY_HINT=1` to suppress it in both the CLI and TUI.

## Device OIDC: declare your organization's issuer
```toml
address = "https://vault.customer.example"

[auth]
method = "device"
issuer = "https://login.customer.example/realms/customer"
client_id = "codetether-cli"
mount = "customer-jwt"
role = "codetether-device"
```

Use the exact issuer advertised by your provider's OIDC discovery document, not
just its hostname. The public client must have device authorization enabled.
CodeTether checks the discovered issuer and requires device/token endpoints to
belong to that issuer's origin. It exchanges the resulting JWT through the
specified Vault mount and role. No client secret belongs in this file.

For a Keycloak realm, the issuer has the form
`https://auth.example.org/realms/realm-name`; realm names are not SPIFFE trust
domains and are not inferred from one another.

## Browser OIDC: use the IdP configured in Vault

```toml
address = "https://vault.customer.example"

[auth]
method = "oidc"
mount = "customer-oidc"
role = "codetether"
```

This flow requires the HashiCorp `vault` CLI. Vault's administrator configures the
upstream issuer, OIDC client, redirect URIs, and allowed claims at this auth
mount. CodeTether deliberately does not take an issuer/client override for this
method: those values belong to Vault's server-side trust configuration.

## SPIFFE: declare the workload identity and source

```toml
address = "https://vault.customer.example"

[auth]
method = "spiffe"

[auth.settings]
role = "codetether-agent"
mount = "spiffe"
audience = "vault"
trust_domain = "customer.example"
spiffe_id = "spiffe://customer.example/workloads/codetether-agent"

[auth.settings.source]
kind = "socket"
path = "/run/spire/agent.sock"
```

For a rotated JWT-SVID file, use `kind = "svid_file"` and an absolute file path.
Paths in this declaration are filesystem paths, not `unix://` URIs; shell
variables and `~` are not expanded. Choose the actual enrolled domain and ID.
Importing this example does not enroll a workload or migrate a trust domain.

Import only records the declaration. Explicit `vault login` verifies the pinned
identity and Vault access before saving the verified SPIFFE settings. Later
processes obtain fresh short-lived credentials automatically, without saving a
Vault token. An unavailable source or mismatched pin fails closed. See
[SPIFFE authentication](vault_spiffe.md) for enrollment and runtime details.

## Persistence, security, and compatibility

- `identity set` reads a local file, limited to 64 KiB. A `.toml` extension selects
  TOML; other extensions are parsed as JSON. JSON uses the same nested fields.
- Import replaces the single active user identity and **clears old credentials**,
  even when the Vault address is unchanged. Invalid imports leave the old profile
  untouched. No authentication or remote configuration change happens on import.
- Settings are saved in CodeTether's private user Vault profile, not a repository
  config. `CODETETHER_VAULT_CONFIG_DIR` can select an absolute profile directory.
  Editing the declaration file afterward has no effect until it is re-imported.
- `identity show` prints public settings only, never a stored token. Tokens,
  client secrets, refresh tokens, and unknown schema fields are rejected in
  declarations. Treat internal URLs and workload IDs as organizational metadata.
- OIDC/device login saves the validated Vault token and its public login settings.
  Background processes reuse that token and never launch a browser. When a new
  interactive login is necessary, run `vault login` again; there is no automatic
  OIDC refresh-token flow. SPIFFE instead retains its renewal/reauthentication
  source. Failed logins preserve the previous profile.
- Explicit `vault login token|oidc|device|spiffe` commands still work. Successful
  OIDC/device/SPIFFE login updates the saved declaration; token login clears it.
  Legacy SPIFFE profiles can also use bare `vault login`.
- `vault logout` clears credentials and the declaration. Changing `vault url`
  clears both; setting the same URL retains them. Neither revokes remote tokens.
- Explicit workload environment authentication and `CODETETHER_VAULT_SOURCE=env`
  retain precedence over saved profiles at runtime. Importing a declaration
  does not alter the process environment.
- Declaring an issuer does not make it trusted. A Vault administrator must
  configure the issuer/signing keys, audience restrictions, role bindings and
  policies independently. Import never changes the IdP or Vault deployment.