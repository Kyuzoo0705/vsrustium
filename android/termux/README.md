# Extension host on Termux

The APK cannot execute Bun (Android 10+ blocks exec of app-owned binaries and Termux's files are in another app's
data directory). Termux runs the host instead; the two processes talk over loopback TCP.

## Contract

The app:

1. Reads the staged runtime path and the extension-host bundle from `~/.vsrustium/`.
2. Sends Termux a `RUN_COMMAND` intent:
   - `RUN_COMMAND_PATH`: `/data/data/com.termux/files/usr/bin/bash`
   - `RUN_COMMAND_ARGUMENTS`: `[run-exthost.sh, <port>, <bundle.js>, <preload.js>]`
   - `RUN_COMMAND_WORKDIR`: the Termux home (or the workspace)
   - `RUN_COMMAND_BACKGROUND`: `true`
3. Calls `ExtensionHost::start_external`, which binds `127.0.0.1:<port>`, passes the port to the launcher, and accepts
   the host's connection.

`exthost-preload.js` is loaded with `bun --preload` before the bundle. It treats an all-digit
`VSCODE_EXTHOST_IPC_HOOK` as `127.0.0.1:<port>`; a normal socket path still works, so the same bundle runs on desktop.

## Files

- `run-exthost.sh` — Termux-side launcher; checks `bun`, sets the hook and exec's Bun.
- `exthost-preload.js` — the TCP shim.

The runtime (`bootstrap-exthost.js`, its `node_modules`, built-in extensions) is staged into Termux home by the app
from the APK, not read from shared storage: `/sdcard` is mounted noexec and does not support the pnpm symlink layout.
User extensions and the profile live on shared storage (`/sdcard/Android/media/dev.vsrustium.android/`) so both
processes can read them.
