#!/usr/bin/env bash
# Switch all native clients to the service after administrative migration.
set -euo pipefail
[[ $EUID == 0 ]] || { echo 'Run as root after importing existing journals' >&2; exit 1; }
systemctl is-active --quiet codetether-task-store.service
[[ -S /run/codetether-tasks/socket ]] || exit 1
umask 022
printf '/run/codetether-tasks/socket\n' > /etc/codetether/task-store.socket.new
chown root:root /etc/codetether/task-store.socket.new
chmod 0644 /etc/codetether/task-store.socket.new
mv -T /etc/codetether/task-store.socket.new /etc/codetether/task-store.socket
echo 'Protected storage enabled. Restart clients through codetether-protected.'
