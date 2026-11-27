#!/usr/bin/env bash
# Drop escalation paths even when the agent selects full-access tool mode.
set -euo pipefail
[[ $EUID == 0 && $# -ge 2 ]] || { echo 'Usage (root): codetether-protected CLIENT_USER ROOT_OWNED_CODETETHER [arguments...]' >&2; exit 1; }
client=$1
binary=$(realpath -e "$2")
shift 2
client_uid=$(id -u "$client")
expected=$(sed -n 's/^TASK_STORE_CLIENT_UID=//p' /etc/codetether/task-store.env)
[[ $client_uid == "$expected" && $client_uid != 0 && -x $binary ]] || exit 1
[[ -f /etc/codetether/task-store.socket ]] || { echo 'Activate protected storage first' >&2; exit 1; }
candidate=$binary
while :; do
    [[ $(stat -c %u "$candidate") == 0 ]] || { echo "Not root-owned: $candidate" >&2; exit 1; }
    mode=$(stat -c %a "$candidate")
    (( (8#$mode & 0022) == 0 )) || { echo "Writable trusted path: $candidate" >&2; exit 1; }
    [[ $candidate == / ]] && break
    candidate=$(dirname "$candidate")
done
exec /usr/bin/setpriv --reuid "$client_uid" --regid "$(id -g "$client")" \
    --clear-groups --no-new-privs --bounding-set=-all --inh-caps=-all --ambient-caps=-all \
    --reset-env "$binary" "$@"
