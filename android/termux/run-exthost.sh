#!/usr/bin/env bash
# Runs the VSRustium extension host inside Termux. Started by the app with Termux's RUN_COMMAND service:
#   bash run-exthost.sh <port> <bootstrap-exthost.js> <exthost-preload.js>
# The app listens on 127.0.0.1:<port>; the preload turns that numeric hook into a TCP connection.
set -euo pipefail

port="${1:?usage: run-exthost.sh <port> <bundle.js> <preload.js>}"
bundle="${2:?bundle path}"
preload="${3:?preload path}"

# RUN_COMMAND has no terminal: keep the host's output on shared storage so a failed start is diagnosable.
# Probe the write first: a read-only /sdcard must not take the host down with the redirect.
log="/sdcard/Android/media/dev.vsrustium.android/exthost.log"
if : >>"$log" 2>/dev/null; then
	exec >>"$log" 2>&1
fi
echo "run-exthost: port=$port bundle=$bundle preload=$preload"

bun="$(command -v bun || true)"
[ -n "$bun" ] || bun=/data/data/com.termux/files/usr/bin/bun
if [ ! -x "$bun" ]; then
	echo "run-exthost: bun is not installed in Termux (pkg install bun)" >&2
	exit 127
fi

export VSCODE_EXTHOST_IPC_HOOK="$port"
export VSCODE_HANDLES_UNCAUGHT_ERRORS=true
export DO_NOT_TRACK=1

exec "$bun" --conditions=module-sync --preload "$preload" "$bundle" --skipWorkspaceStorageLock
