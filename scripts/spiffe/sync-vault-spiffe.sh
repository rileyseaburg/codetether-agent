#!/usr/bin/env bash
# Synchronize HashiCorp Vault's auth/spiffe mount and CodeTether SPIFFE roles
# with the live Kubernetes cluster SPIRE server OIDC discovery endpoint.
set -euo pipefail
set +x

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
MOUNT="${VAULT_AUTH_MOUNT:-spiffe}"
SPIRE_NS="${SPIRE_NAMESPACE:-spire}"
OIDC_CERT_SECRET="${SPIRE_OIDC_CERT_SECRET:-spire-spiffe-oidc-discovery-provider-cert}"
JWKS_URL="${SPIRE_JWKS_URL:-https://spire-spiffe-oidc-discovery-provider.spire.svc.cluster.local/keys}"
BOUND_ISSUER="${SPIRE_ISSUER:-https://oidc-discovery.codetether.io}"

if ! vault auth list -format=json | jq -e --arg key "${MOUNT}/" 'has($key)' >/dev/null; then
  vault auth enable -path="$MOUNT" jwt
fi

CA_PEM="$(kubectl -n "$SPIRE_NS" get secret "$OIDC_CERT_SECRET" -o jsonpath='{.data.ca\.crt}' | base64 -d)"
if [ -z "$CA_PEM" ]; then
  echo "ERROR: empty CA certificate in $SPIRE_NS/$OIDC_CERT_SECRET" >&2
  exit 1
fi

jq -n \
  --arg jwks_url "$JWKS_URL" \
  --arg jwks_ca_pem "$CA_PEM" \
  --arg bound_issuer "$BOUND_ISSUER" \
  '{jwks_url: $jwks_url, jwks_ca_pem: $jwks_ca_pem, bound_issuer: $bound_issuer}' |
  vault write "auth/${MOUNT}/config" - >/dev/null

for role in codetether-harvester codetether-worker codetether-agent; do
  vault write "auth/${MOUNT}/role/${role}" "@${SCRIPT_DIR}/vault-role-${role}.json" >/dev/null
done

echo "Synced Vault auth/${MOUNT}/config and roles (codetether-harvester, codetether-worker, codetether-agent) with cluster SPIRE."
