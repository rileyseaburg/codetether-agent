//! Public, non-secret startup copy shared by both frontends.
pub(super) const SETUP: &str = "Vault identity setup: SPIFFE is not configured for this session.
This version supports SPIFFE workload identity for renewable Vault access,
without saving a long-lived Vault token. Let's set it up if your organization uses SPIFFE:
  codetether vault identity setup
Run this in your shell. It suggests local defaults, asks questions, and offers
to inspect your selected SPIFFE source. Review and confirm before it creates
customer-identity.toml, then choose whether to authenticate and save the login.
Existing files are never overwritten; failed authentication preserves your login.
Offline template alternative: codetether vault identity init --method spiffe
SPIRE enrollment and Vault trust must already be configured by your administrator.
SPIFFE is optional; token, browser OIDC and device OIDC remain supported.
Help: codetether vault identity setup --help | docs/customer_identity.md
Hide this notice: CODETETHER_HIDE_IDENTITY_HINT=1";

pub(super) const ENROLL: &str =
    "Vault identity setup: a SPIFFE declaration is saved, but enrollment is not finished.
Run `codetether vault login` in your shell, then `codetether vault status`.
This verifies the workload identity and saves renewable settings, not a long-lived token.
Your administrator must configure SPIRE enrollment and Vault trust first.
Help: codetether vault identity init --help | docs/customer_identity.md
Hide this notice: CODETETHER_HIDE_IDENTITY_HINT=1";
