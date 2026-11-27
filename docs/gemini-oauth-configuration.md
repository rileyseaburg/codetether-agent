# Gemini CLI and Antigravity OAuth configuration

## Personal Google account sign-in

```sh
codetether auth antigravity          # Import the existing agy cache, or sign in
codetether auth antigravity --login  # Always start a fresh Google sign-in
```

Personal-account users should **not create their own Google Cloud OAuth application**
or supply a Cloud project just to sign in. The account grant and the OAuth
application configuration are different things. `--project` remains optional for
Workspace/licensed accounts.

The deployment must provide an Antigravity-compatible application configuration.
CodeTether does not bundle the application secret. A successful SPIFFE/Vault login
establishes access to Vault; it does not establish that this configuration exists.

## Deployment configuration in Vault

Provision an `antigravity_oauth` object containing matching `client_id` and
`client_secret` strings in the **`gemini-cli` provider record**. With default Vault
settings this is `secret/codetether/providers/gemini-cli`; the configured mount
and provider namespace still apply. Merge this object with existing record fields,
and keep real values out of source control, logs, and command history.

The pair must belong to the application registered for
`https://antigravity.google/oauth-callback` and the Antigravity scopes. An arbitrary
personal Cloud project's OAuth pair, or the Gemini CLI application's pair, is
not interchangeable with it. Provisioning/distribution of the actual application
pair is an operator responsibility; this change does not create such a pair.

The auth command reads the provider record strictly, then resolves one application:

1. The Vault `antigravity_oauth` object.
2. A previously saved `client_id` / `client_secret` pair **only when** the record
   identifies it with `oauth_provider: "antigravity"`.
3. For development, both environment variables below, unless
   `CODETETHER_DISABLE_ENV_FALLBACK` is `1` or `true` (case-insensitive).

- `ANTIGRAVITY_OAUTH_CLIENT_ID`
- `ANTIGRAVITY_OAUTH_CLIENT_SECRET`

Vault read failures or incomplete Vault application configuration are errors,
not reasons to silently use a different application. Legacy untagged token
records are not assumed to belong to Antigravity. Configure the nested object
when migrating those records; do not merely relabel a Gemini CLI grant.

The same resolved application is used for the authorization URL, code exchange,
and cache import. Both client fields are saved alongside the account tokens and
the application marker. Existing provider configuration and project selection
are retained unless explicitly overridden, so subsequent provider processes can
refresh using the saved pair without the original shell environment.

An absent cache enters browser sign-in. An existing unreadable or malformed cache
reports its import error; use `--login` deliberately to bypass it. Native caches
with no absolute expiry are refreshed rather than treated as fresh on every read.

## Provider-library and Gemini CLI token refresh

Library callers can use `auth::AntigravityOAuthClient` to inject trusted application
configuration without process-environment mutation. Legacy environment-only helper
functions remain environment-only; the CLI owns the async Vault lookup.

Gemini CLI refresh accepts a matching `client_id` / `client_secret` pair in its
credential record. Its legacy environment settings are `GEMINI_CLI_OAUTH_CLIENT_ID`
and `GEMINI_CLI_OAUTH_CLIENT_SECRET`. A configured environment secret is attached
to an explicit ID only when those IDs match. Access-token-only credentials supplied
directly to the provider still work until refresh is required.