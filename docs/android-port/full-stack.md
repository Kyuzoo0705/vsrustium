# Android full stack: runtime, Termux, extensions

Status: design locked; implementation in progress on branches `android-gpui`, `android-exthost`, `android-stack`.
Every APK is built by `.github/workflows/android.yml`; local `cargo check` is only a fast error filter, never a deliverable.

## Why the split

Android 10+ blocks an app from `exec`ing binaries it ships or that live in another app's data directory.
Bun/Node therefore cannot run inside the VSRustium APK. Termux can run them (it targets an older SDK and owns its
prefix), so the extension host and the PTY live in Termux; the APK is the UI.

The two processes are different UIDs and cannot share app-private files or Unix sockets. The bridge is loopback TCP:

- `127.0.0.1:<port>` for the extension host's `PersistentProtocol` socket.
- `127.0.0.1:<port>` for the terminal byte stream (later milestone).
- `/sdcard/Android/media/dev.vsrustium.android/` for files both sides must read (profiles, extensions, installed VSIX).
- Termux home (`~/.vsrustium/`) for the runtime itself: bundle, host `node_modules`, built-in extensions.

Shared media is FUSE: no symlinks, no exec. The runtime's pnpm tree therefore lives in Termux home and is staged
from the APK over loopback HTTP, not copied through `/sdcard`.

## Runtime layout

```
Termux ~/.vsrustium/
  app/
    out-exthost/bootstrap-exthost.js
    out-exthost/node_modules/        # host externals, pnpm layout + symlinks intact
    extensions/                      # built-in extensions, symlinks intact
    node_modules/                    # AMD modules the host loads at runtime
  android/
    exthost-preload.js               # numeric hook -> TCP 127.0.0.1:port
    run-exthost.sh                   # bun --preload ...
  runtime.json                       # version/hash of the staged runtime
```

```
/sdcard/Android/media/dev.vsrustium.android/
  profile/                           # --user-data-dir: settings, globalStorage, logs, workspaceStorage
  extensions/                        # user extensions installed from VSIX or Open VSX
  workspaces/                        # optional default workspace root
  builtins.json                      # manifest the app scans instead of reading Termux home
```

`builtins.json` is written by the runtime stager (CI-side Bun) so the app can build extension-host init data without
reading the Termux home directory. Entries carry the Termux `location` the host must load from.

## CI pipeline (single source of truth)

1. Checkout, Rust target, NDK, cargo-ndk (existing steps).
2. Clone VS Code 1.148.0 into `upstream/`, `pnpm install`, `pnpm run compile` (same recipe as `linux.yml`).
3. `bun port/tools/build-exthost`.
4. `port/tools/package-android-runtime` -> `out-android/runtime.tar.gz` + `builtins.json`:
   reuse `copyAppFiles` so built-ins and the host get exactly the packages the desktop build ships.
5. Gradle packages `runtime.tar.gz` as an APK asset.
6. `cargo ndk ... build -p app` builds the real workbench as a cdylib (`libvsrustium_android.so`), not the shell.
7. Gradle `assembleDebug`, upload `app-debug.apk`.

First run in the app:

1. Extract `runtime.tar.gz` to Termux home. The APK cannot write there, so it serves the asset over a one-shot
   loopback HTTP server and starts Termux with a short `bash -c` that downloads and extracts it (`tar -xzf`).
2. Ensure `bun` exists in Termux (`pkg install bun` hint / `bun --version` check), and storage access
   (`termux-setup-storage`) for the shared profile.
3. Start the host: `RUN_COMMAND` -> `bash ~/.vsrustium/android/run-exthost.sh <port> <bundle> <preload>`,
   with the app listening on the TCP port.
4. Init data: `appRoot = ~/.vsrustium/app`, user data = shared profile, extensions = shared `extensions/`.

## Extensions

- **Installable**: VSIX install already exists (`exthost::extension_management::install_vsix`); Android only changes
  the destination to the shared `extensions/` folder and replaces the desktop file dialog with the Android document
  picker (`GpuiPathPicker` from gpui-mobile).
- **Gallery**: `exthost::gallery` already speaks Open VSX; downloads land in shared media and install the same way.
- **Working**: the host is VSRustium's own bundle on Bun, so the extension API surface is the desktop one. Pure-JS
  extensions run unchanged. Native `.node` modules built for glibc do not load on bionic; those features degrade and
  are listed per extension in the UI rather than failing activation silently.
- Built-in extensions run from Termux home; user extensions from shared media. Both are scanned by the host.

## Milestones

1. `gpui_android` compiles against gpui-fast (branch `android-gpui`).
2. `exthost` TCP transport + Termux launcher (branch `android-exthost`).
3. App crate builds as an Android cdylib; workbench opens on GameActivity.
4. CI stages the runtime and ships the real APK.
5. Shared profile + builtins manifest + VSIX install + Open VSX on device.
6. Terminal PTY daemon in Termux (`Bun.spawn` PTY, TCP), bound to the workbench terminal.

## Risks

- gpui-mobile's backend targets `gpui-pre 0.3.12`; the fork's `PlatformWindow`/`Scene`/`gpui_wgpu` may differ.
- GameActivity vs `native-activity`: gpui-mobile's IME path assumes its `GpuiInputActivity`; the GameActivity shell
  must either adopt that activity or reproduce its `InputConnection`.
- FUSE has no symlinks/exec: never stage the pnpm runtime through `/sdcard`.
- Native modules (`@vscode/spdlog`, `kerberos`) have no bionic builds; plan for graceful fallbacks.
