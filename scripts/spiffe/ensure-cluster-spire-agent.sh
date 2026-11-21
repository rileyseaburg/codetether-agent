#!/usr/bin/env bash
# Connect a dedicated CodeTether spire-agent on ubuntu-dev directly to the live
# cluster SPIRE server (spire-server-0 in namespace spire, trust domain codetether.io).
# Join tokens stay strictly in memory across an inherited fd (never argv or disk).
set -euo pipefail
set +x

STATE_DIR="${CODETETHER_SPIRE_STATE_DIR:-$HOME/.local/state/codetether/spire-federated}"
AGENT_BIN="${CODETETHER_SPIRE_AGENT_BIN:-$HOME/.local/share/spotlessbinco/spire/1.15.3/bin/spire-agent}"
KUBE_ARGS=(--context kubernetes-admin@cluster.local -n spire)
FORWARD_PORT="${CODETETHER_SPIRE_FORWARD_PORT:-18082}"
NODE_ALIAS="spiffe://codetether.io/dev/hosts/$(hostname)/codetether-node"
WORKLOAD_ID="spiffe://codetether.io/dev/hosts/$(hostname)/codetether-agent"
UID_VAL="$(id -u)"

[ -x "$AGENT_BIN" ] || { echo "ERROR: spire-agent binary not found at $AGENT_BIN" >&2; exit 1; }

umask 077
mkdir -p "$STATE_DIR/agent"
chmod 700 "$STATE_DIR" "$STATE_DIR/agent"
exec 8>"$STATE_DIR/start.lock"
flock -x 8

kubectl "${KUBE_ARGS[@]}" exec spire-server-0 -c spire-server -- \
  /opt/spire/bin/spire-server bundle show -format pem >"$STATE_DIR/bundle.pem"

cat >"$STATE_DIR/agent.conf" <<EOF
agent {
    data_dir = "${STATE_DIR}/agent"
    log_level = "INFO"
    trust_domain = "codetether.io"
    server_address = "127.0.0.1"
    server_port = "${FORWARD_PORT}"
    socket_path = "${STATE_DIR}/agent.sock"
    trust_bundle_path = "${STATE_DIR}/bundle.pem"
}
plugins {
    KeyManager "disk" {
        plugin_data {
            directory = "${STATE_DIR}/agent"
        }
    }
    NodeAttestor "join_token" {
        plugin_data {}
    }
    WorkloadAttestor "unix" {
        plugin_data {}
    }
}
EOF

ENTRY_COUNT="$(kubectl "${KUBE_ARGS[@]}" exec spire-server-0 -c spire-server -- \
  /opt/spire/bin/spire-server entry show -spiffeID "$WORKLOAD_ID" -output json | jq '.entries | length')"
if [ "$ENTRY_COUNT" = "0" ]; then
  kubectl "${KUBE_ARGS[@]}" exec spire-server-0 -c spire-server -- \
    /opt/spire/bin/spire-server entry create \
      -spiffeID "$WORKLOAD_ID" \
      -parentID "$NODE_ALIAS" \
      -selector "unix:uid:${UID_VAL}" \
      -jwtSVIDTTL 600 \
      -x509SVIDTTL 3600 >/dev/null
fi

if ! ss -H -ltn "sport = :${FORWARD_PORT}" | grep -Fq "127.0.0.1:${FORWARD_PORT}"; then
  nohup kubectl "${KUBE_ARGS[@]}" port-forward --address 127.0.0.1 svc/spire-server "${FORWARD_PORT}:443" \
    8>&- </dev/null >>"$STATE_DIR/port-forward.log" 2>&1 &
  printf '%s\n' "$!" >"$STATE_DIR/port-forward.pid"
  for _ in {1..40}; do
    ss -H -ltn "sport = :${FORWARD_PORT}" | grep -Fq "127.0.0.1:${FORWARD_PORT}" && break
    sleep 0.25
  done
fi

if ! timeout 3 "$AGENT_BIN" healthcheck -socketPath "$STATE_DIR/agent.sock" >/dev/null 2>&1; then
  rm -f "$STATE_DIR/agent.sock"
  TOKEN="$(kubectl "${KUBE_ARGS[@]}" exec spire-server-0 -c spire-server -- \
    /opt/spire/bin/spire-server token generate -spiffeID "$NODE_ALIAS" -ttl 60 -output json | jq -er .value)"
  (
    exec 8>&-
    exec 3<<<"$TOKEN"
    unset TOKEN
    nohup "$AGENT_BIN" run -config "$STATE_DIR/agent.conf" -joinTokenFile /dev/fd/3 \
      </dev/null >>"$STATE_DIR/agent.log" 2>&1 &
    printf '%s\n' "$!" >"$STATE_DIR/agent.pid"
  )
  unset TOKEN
  for _ in {1..40}; do
    timeout 3 "$AGENT_BIN" healthcheck -socketPath "$STATE_DIR/agent.sock" >/dev/null 2>&1 && break
    sleep 0.5
  done
fi

timeout 5 "$AGENT_BIN" healthcheck -socketPath "$STATE_DIR/agent.sock" >/dev/null
echo "Cluster SPIRE agent ready: unix://${STATE_DIR}/agent.sock (${WORKLOAD_ID})"
