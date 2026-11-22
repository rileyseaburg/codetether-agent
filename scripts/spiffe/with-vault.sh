#!/usr/bin/env bash
# Launch CodeTether with socket-backed SPIFFE auth; never save or print tokens.
set +x
set -euo pipefail

if [[ "${BASH_SOURCE[0]}" != "$0" ]]; then
  echo "Run this script; do not source it. Pass the CodeTether command as arguments." >&2
  return 2
fi
if [[ $# == 0 || ${1:-} == --help || ${1:-} == -h ]]; then
  cat <<'HELP'
Usage: bash scripts/spiffe/with-vault.sh [--] <codetether arguments...>
Examples:
  bash scripts/spiffe/with-vault.sh models --provider openai-codex --json
  bash scripts/spiffe/with-vault.sh tui --yolo --no-a2a

Settings (environment):
  CODETETHER_BIN           Executable (default: codetether on PATH)
  VAULT_ADDR              Default: https://vault.spotlessbinco.com
  VAULT_SPIFFE_ROLE       Default: codetether-agent
  VAULT_AUTH_MOUNT        Default: spiffe
  VAULT_SPIFFE_AUDIENCE   Default: vault
  VAULT_SPIFFE_SOCKET     Or SPIFFE_ENDPOINT_SOCKET; default: local enrolled socket
  VAULT_SPIFFE_TRUST_DOMAIN / SPIFFE_TRUST_DOMAIN   Optional strict domain pin
  VAULT_SPIFFE_ID / CODETETHER_SPIFFE_ID            Optional strict identity pin

Without a domain pin, use the identity verified by the selected local SPIRE socket.
No realm, Vault role, SPIRE deployment, shell profile, or saved login is changed.
This runs CodeTether, not HashiCorp's vault CLI. Existing processes are unaffected.
HELP
  exit 0
fi
[[ ${1:-} != -- ]] || shift
[[ $# -gt 0 ]] || { echo "Missing CodeTether command" >&2; exit 2; }

bin="${CODETETHER_BIN:-codetether}"
command -v -- "$bin" >/dev/null || { echo "CodeTether executable not found" >&2; exit 1; }
command -v jq >/dev/null || { echo "jq is required for SPIRE identity inspection" >&2; exit 1; }
socket="${VAULT_SPIFFE_SOCKET:-${SPIFFE_ENDPOINT_SOCKET:-unix://$HOME/.local/state/codetether/spire-federated/agent.sock}}"
[[ $socket == unix:///* ]] || { echo "SPIRE endpoint must be an absolute unix:/// socket" >&2; exit 1; }
[[ -S ${socket#unix://} ]] || { echo "SPIRE socket is missing; start/enroll the local SPIRE agent first" >&2; exit 1; }
domain="${VAULT_SPIFFE_TRUST_DOMAIN:-${SPIFFE_TRUST_DOMAIN:-}}"
identity="${VAULT_SPIFFE_ID:-${CODETETHER_SPIFFE_ID:-}}"

# Explicitly select workload auth, bypassing saved-login and stale token paths.
unset VAULT_TOKEN VAULT_TOKEN_FILE VAULT_ROLE VAULT_SPIFFE_SVID_FILE
export VAULT_ADDR="${VAULT_ADDR:-https://vault.spotlessbinco.com}"
export VAULT_AUTH_METHOD=spiffe CODETETHER_VAULT_SOURCE=env
export VAULT_SPIFFE_ROLE="${VAULT_SPIFFE_ROLE:-codetether-agent}"
export VAULT_AUTH_MOUNT="${VAULT_AUTH_MOUNT:-spiffe}"
export VAULT_SPIFFE_AUDIENCE="${VAULT_SPIFFE_AUDIENCE:-vault}"
export VAULT_SPIFFE_SOCKET="$socket" SPIFFE_ENDPOINT_SOCKET="$socket"

inspect=(vault spiffe --socket "$socket" --audience "$VAULT_SPIFFE_AUDIENCE")
[[ -z $domain ]] || inspect+=(--trust-domain "$domain")
[[ -z $identity ]] || inspect+=(--spiffe-id "$identity")
report="$("$bin" "${inspect[@]}")" || {
  echo "SPIRE inspection failed; not launching CodeTether or falling back to saved tokens" >&2
  exit 1
}
domain_found="$(jq -er '.trust_domain | select(type == "string" and length > 0)' <<<"$report")"
identity_found="$(jq -er '.spiffe_id | select(type == "string" and length > 0)' <<<"$report")"
jq -e --arg domain "$domain_found" --arg identity "$identity_found" '
  .bundle_synced == true and .source == "spire_workload_api" and
  (.bundle_trust_domains | index($domain) != null) and
  ($identity | startswith("spiffe://" + $domain + "/"))
' <<<"$report" >/dev/null || { echo "SPIRE returned an unverified identity" >&2; exit 1; }
[[ -z $domain || $domain == "$domain_found" ]] || { echo "SPIRE trust-domain pin mismatch" >&2; exit 1; }
[[ -z $identity || $identity == "$identity_found" ]] || { echo "SPIRE identity pin mismatch" >&2; exit 1; }
export VAULT_SPIFFE_TRUST_DOMAIN="$domain_found" SPIFFE_TRUST_DOMAIN="$domain_found"
export VAULT_SPIFFE_ID="$identity_found" CODETETHER_SPIFFE_ID="$identity_found"
printf 'Using SPIRE identity: %s\n' "$identity_found" >&2
if [[ $domain_found != codetether.run ]]; then
  printf 'Note: enrolled trust domain is %s, not the configured target codetether.run; no migration performed.\n' "$domain_found" >&2
fi
echo "Launching with SPIFFE Vault authentication; inspection alone does not prove Vault role access." >&2
exec "$bin" "$@"