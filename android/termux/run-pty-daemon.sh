#!/usr/bin/env bash
# Termux-side PTY daemon: spawns the terminals' shells for the APK, which cannot exec them itself. Started by the app
# with Termux's RUN_COMMAND intent: bash run-pty-daemon.sh <port>
set -euo pipefail

port="${1:?usage: run-pty-daemon.sh <port>}"

if ! command -v bun >/dev/null 2>&1; then
	echo "run-pty-daemon: bun is not installed in Termux (pkg install bun)" >&2
	exit 127
fi

exec bun "$(dirname "$0")/pty-daemon.js" "$port"
