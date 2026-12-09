# Android port

Status: **milestone 0 (build + shell), CI green**. The APK from `.github/workflows/android.yml`
opens a touch surface; it is not the workbench. This file is the map for the rest.

Verified: run `48273270208` builds `app-debug.apk` (12 MB, `dev.vsrustium.android`, arm64,
minSdk 24); artifact `vsrustium-android-d90929d`. Runtime on device is not yet checked.

## Why this is a port, not a build flag

VSRustium draws with GPUI (`gpui-fast` at `f0a91cf`). GPUI has platform backends for macOS,
iOS, Windows, Linux and wasm — not Android:

- `gpui_platform/Cargo.toml` has no `cfg(target_os = "android")` dependency.
- `gpui_platform::current_platform()` is a `cfg_select!` with no android arm, so the crate
  does not compile for `aarch64-linux-android`.
- `native/crates/app/Cargo.toml` carries macOS/Windows/Linux-only deps and builds a `bin`.

ArtCraft ports because egui/eframe already have an Android backend; its adapters only add
GameActivity, SAF, IME and Termux bridges. Here the equivalent backend must be written.

## Milestones

### 0. Pipeline and shell (done)

- `android/` Gradle + GameActivity shell, eframe/egui wgpu surface, touch dots.
- `.github/workflows/android.yml`: NDK 27 + cargo-ndk + Gradle 8.9, arm64 debug APK artifact.
- Debug-signed only. Move signing to `KEYSTORE_BASE64`/password secrets before any release.

### 1. `gpui_android`

New crate beside `gpui_ios` (14 files, ~145 KB is the size to expect). It implements
`gpui::Platform`/`Window` on top of `android-activity` + GameActivity:

- event loop: `android_main`, lifecycle (`MainEvent`), input queue, wakeups;
- window: `ANativeWindow` -> wgpu surface (`wgpu::Instance::create_surface_unsafe`), resize on
  `configChanges`, scale from `AndroidApp::config().density()` and safe-area insets;
- input: touch -> pointer with slop/long-press -> right click, two-finger scroll, hover from
  mouse/trackpad, hardware key chords; back button -> `Platform::on_back`;
- IME: reuse the hidden-1x1-view pattern from artcraft-android's `ArtCraftInputView.java`
  (winit never delivers committed text); poll into `PlatformInput::Text`;
- clipboard via JNI `ClipboardManager`; fonts from `/system/fonts`;
- accessibility can come last (`accesskit_android` does not exist; return inert nodes).

Wire it through `gpui_platform`: add the android arm and dependency, optionally vendor
`gpui_platform` alongside the existing `gpui`/`gpui_apple`/`gpui_windows` patches.
`gpui_wgpu/Cargo.toml` needs android added to its `wgpu` target cfg; the renderer itself is
platform-neutral.

### 2. The app crate on Android

- Change `native/crates/app` to also build a `cdylib` for Android (or add
  `native/crates/app-android` that owns `android_main` and calls the workbench constructor).
- VS Code upstream: Actions checks out 1.148.0 and `pnpm compile` as CI already does. The
  workbench needs those files staged into app storage on first run, like the desktop app reads
  them now.
- Extension host: **Bun has no Android build.** Ship the workbench without extensions first;
  later either run Bun in Termux over a socket or embed a minimal Node. Do not block
  milestone 2 on this.

### 3. Touch and keyboard from the desktop UI

- The workbench assumes mouse and window chrome. Map: tap = click, drag = select/pan, long
  press = context menu, two fingers = wheel, Back = history back, hardware Ctrl/Alt/Shift
  chords pass through.
- Soft keyboard: show/hide from the focused text input; reuse the artcraft input-view queue.
- No window management on phones; the workbench becomes single-window.

### 4. Terminal through Termux

Android 10+ forbids `exec` of binaries outside the APK lib dir, so the pty in
`app/src/terminal/pty.rs` cannot spawn a shell. The artcraft CoimanIDE pattern is the reference:

- `TermuxBroker.java`: send commands with Termux's `RUN_COMMAND` intent
  (`com.termux.RUN_COMMAND`), permission `com.termux.permission.RUN_COMMAND`, with
  `allow-external-apps=true` on the Termux side;
- stage stdin/stdout/stderr through files/FIFOs under shared storage
  (`/sdcard/Documents/VSRustiumTermux/`), as CoimanIDE's C shims do;
- keep VS Code's terminal UI and `ghostty_vt`; replace only the process backend. No job
  control, no full-screen TUIs, no signals — document that limit in the terminal.

## Build and test

CI is the only supported build. `workflow_dispatch` the Android workflow, download the artifact,
install with `adb install -r`. Expect the first `gpui_android` CI runs to fail at compile until
the `Platform` impl is complete; that is the milestone's burn-down list, not a broken pipeline.
