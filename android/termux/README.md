# Extension host on Termux

The APK cannot execute Bun (Android 10+ blocks exec of app-owned binaries and Termux's files are in another app's
data directory). Termux runs the host instead; the two processes talk over loopback TCP.

The same bridge carries the terminals: `pty-daemon.js` (started with `RUN_COMMAND`) listens on loopback and spawns
the shells, one connection per terminal, because only Termux can exec its own bash.

## Contract

The app:

1. Reads the staged runtime path, the extension-host bundle and the PTY daemon from `~/.vsrustium/`.
2. Sends Termux a `RUN_COMMAND` intent:
   - `RUN_COMMAND_PATH`: `/data/data/com.termux/files/usr/bin/bash`
   - `RUN_COMMAND_ARGUMENTS`: `[run-exthost.sh, <port>, <bundle.js>, <preload.js>]`
   - `RUN_COMMAND_WORKDIR`: the Termux home (or the workspace)
   - `RUN_COMMAND_BACKGROUND`: `true`
3. Calls `ExtensionHost::start_external`, which binds `127.0.0.1:<port>`, passes the port to the launcher, and accepts
   the host's connection.
4. Starts `run-pty-daemon.sh <port>` the same way on the first terminal; each terminal opens one TCP connection.

`exthost-preload.js` is loaded with `bun --preload` before the bundle. It treats an all-digit
`VSCODE_EXTHOST_IPC_HOOK` as `127.0.0.1:<port>`; a normal socket path still works, so the same bundle runs on desktop.

## Setup (once)

0. Install Termux **before** this APK: it defines the `com.termux.permission.RUN_COMMAND` permission. The permission is dangerous, so the APK asks for it on first launch; allow it, or the host and terminals cannot start.
1. Install Bun in Termux: `pkg install bun`.
2. Allow other apps to run commands in Termux (the APK's `RUN_COMMAND` intents are rejected otherwise):
   `printf 'allow-external-apps=true\n' >> ~/.termux/termux.properties && termux-reload-settings`
3. Grant storage access once: `termux-setup-storage`. Termux reads the profile and user extensions from
   `/sdcard/Android/media/dev.vsrustium.android/`.
4. Download the runtime from the `android-runtime` release and extract it into Termux home:
   `mkdir -p ~/.vsrustium && curl -L https://github.com/Kyuzoo0705/vsrustium/releases/download/android-runtime/vsrustium-termux-arm64.tar.gz | tar -xz -C ~/.vsrustium`

The APK extracts `product.json` and the built-in extensions into its own shared media on first launch.
An APK installed from a build older than the stable signing key must be uninstalled once: Android refuses an update signed with another key.

## Signing

The APK job signs with the repository secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD` and `ANDROID_KEY_ALIAS`, so every build installs over the last one; without them a local build is debug-signed.

## Files

- `run-exthost.sh` — Termux-side launcher; checks `bun`, sets the hook and exec's Bun.
- `exthost-preload.js` — the TCP shim.
- `run-pty-daemon.sh`, `pty-daemon.js` — the terminals' PTY daemon.

The runtime (`bootstrap-exthost.js`, its `node_modules`, built-in extensions) lives in `~/.vsrustium/app`: `/sdcard`
mounts noexec and supports no symlinks, so the pnpm tree cannot live there. User extensions and the profile live on
shared storage (`/sdcard/Android/media/dev.vsrustium.android/`) so both processes can read them.
