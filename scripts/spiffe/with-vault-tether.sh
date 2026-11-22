#!/usr/bin/env bash
# Terminal-preserving handoff only. SPIFFE policy lives in with-vault.tether.
set +x
if [[ ${BASH_SOURCE[0]} != "$0" ]]; then
  echo 'Run this launcher; do not source it.' >&2
  return 2
fi
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
ts=${TETHERSCRIPT_BIN:-tetherscript}
command -v jq >/dev/null || { echo 'jq is required for argv decoding' >&2; exit 1; }
# Avoid the interpreter's eager Vault-provider initialization during bootstrap.
plan=$(env -u VAULT_TOKEN -u TETHERSCRIPT_PROVIDER -u TETHERSCRIPT_AGENT_PROVIDER \
  "$ts" run --access-mode full "$here/with-vault.tether" -- "$@")
mode=$(jq -er '.mode' <<<"$plan")
if [[ $mode == help ]]; then
  jq -er '.help' <<<"$plan"
  exit 0
fi
jq -e '.mode == "exec" and (.argv | type == "array" and length > 0 and all(.[]; type == "string" and (contains("\u0000") | not)))' <<<"$plan" >/dev/null
umask 077
args_file=$(mktemp)
trap 'rm -f -- "$args_file"' EXIT
jq -j '.argv[] | ., "\u0000"' <<<"$plan" >"$args_file"
mapfile -d '' -t command <"$args_file"
rm -f -- "$args_file"
trap - EXIT
jq -r '"Using SPIRE identity: " + .identity, (.warning | select(length > 0))' <<<"$plan" >&2
echo 'Launching with SPIFFE Vault authentication; inspection alone does not prove Vault role access.' >&2
unset plan
exec "${command[@]}"
