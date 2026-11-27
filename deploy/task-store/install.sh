#!/usr/bin/env bash
# Install reviewed CI binaries; migration and activation remain explicit.
set -euo pipefail
[[ $EUID == 0 && $# == 4 ]] || { echo 'Usage (root): install.sh CLIENT_USER WORKSPACE SERVICE_BINARY REVIEW_BINARY' >&2; exit 1; }
id "$1" >/dev/null 2>&1 || useradd --system --create-home --home-dir "/var/lib/$1" --shell /usr/sbin/nologin "$1"
client_uid=$(id -u "$1")
[[ $client_uid != 0 ]] || { echo 'The agent client must not be root' >&2; exit 1; }
[[ $1 != codetether-tasks && $(id -G "$1" | wc -w) == 1 && $(getent passwd "$1" | cut -d: -f7) == /usr/sbin/nologin ]] || { echo 'Use a dedicated nologin runtime account without supplementary groups or administrator credentials' >&2; exit 1; }
workspace=$(realpath -e "$2")
[[ -d $workspace && $workspace != *$'\n'* && $workspace != *$'\r'* ]] || exit 1
runuser -u "$1" -- test -w "$workspace" || { echo 'Give the dedicated runtime account a writable workspace first' >&2; exit 1; }
[[ -x $3 && -x $4 && -x /usr/bin/bwrap && -x /usr/bin/setpriv ]] || { echo 'Missing executable or required bwrap/setpriv' >&2; exit 1; }
id codetether-tasks >/dev/null 2>&1 || useradd --system --home-dir /var/lib/codetether-tasks --shell /usr/sbin/nologin codetether-tasks
install -d -o root -g root -m 0755 /etc/codetether /usr/local/libexec
install -o root -g root -m 0755 "$3" /usr/local/libexec/codetether-task-store-service
install -o root -g root -m 0755 "$4" /usr/local/libexec/codetether-task-review
script_dir=$(cd -- "$(dirname -- "$0")" && pwd)
install -o root -g root -m 0755 "$script_dir/launch.sh" /usr/local/libexec/codetether-protected
install -o root -g root -m 0644 "$script_dir/codetether-task-store.service" /etc/systemd/system/
escaped=${workspace//\\/\\\\}
escaped=${escaped//\"/\\\"}
umask 077
printf 'TASK_STORE_CLIENT_UID=%s\nTASK_STORE_WORKSPACE="%s"\n' "$client_uid" "$escaped" > /etc/codetether/task-store.env
chown root:root /etc/codetether/task-store.env
chmod 0600 /etc/codetether/task-store.env
systemctl daemon-reload
systemctl enable --now codetether-task-store.service
echo 'Installed. Stop agent sessions, import existing journals, then run activate.sh.'
