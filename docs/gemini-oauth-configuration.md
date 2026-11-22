# Gemini CLI and Antigravity OAuth configuration

The provider no longer ships Google OAuth application IDs or client secrets. Supply the matching application configuration separately from source control.

## Gemini CLI token refresh

Preferred configuration for the existing Vault provider integration is a `client_id` and `client_secret` pair alongside the token fields. The provider also accepts these fields in `GeminiCliCredentials` or the standard OAuth credential cache.

For local development, the fallback environment variables are:

- `GEMINI_CLI_OAUTH_CLIENT_ID`
- `GEMINI_CLI_OAUTH_CLIENT_SECRET`

An explicit credential pair takes precedence. An environment secret is used with an explicit ID only when the configured ID matches, so credentials from different applications are not mixed. Missing configuration produces an error naming the required settings before any token request is sent.

## Antigravity login and cache loading

Set both of these for the Antigravity application used by your login flow:

- `ANTIGRAVITY_OAUTH_CLIENT_ID`
- `ANTIGRAVITY_OAUTH_CLIENT_SECRET`

These settings are required when constructing the login URL, exchanging a code, or loading the Antigravity jetski cache. The existing redirect URI and PKCE behavior are unchanged. Use the application configuration that matches that flow; Gemini CLI and Antigravity application credentials are not interchangeable.

Do not put real values in committed files. Existing access-token-only credentials supplied directly to the provider continue to work without OAuth application configuration until refresh is required.
