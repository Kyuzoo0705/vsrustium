#!/usr/bin/env bash
# Runs the VSRustium extension host inside Termux. Started by the app with Termux's RUN_COMMAND intent:
#   bash run-exthost.sh <port> <bootstrap-exthost.js> <exthost-preload.js>
# The app listens on 127.0.0.1:<port>; the preload turns that numeric hook into a TCP connection.
set -euo pipefail

port="${1:?usage: run-exthost.sh <port> <bundle.js> <preload.js>}"
bundle="${2:?bundle path}"
preload="${3:?preload path}"

if ! command -v bun >/dev/null 2>&1; then
	echo "run-exthost: bun is not installed in Termux (pkg install bun)" >&2
	exit 127
fi

export VSCODE_EXTHOST_IPC_HOOK="$port"
export VSCODE_HANDLES_UNCAUGHT_ERRORS=true
export DO_NOT_TRACK=1

exec bun --conditions=module-sync --preload "$preload" "$bundle" --skipWorkspaceStorageLock
