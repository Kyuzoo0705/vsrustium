# VSRustium Android

Milestone 0: an installable arm64 APK built in GitHub Actions, with touch input, proving the
toolchain before the GPUI backend exists. It is **not** the workbench yet — see
[`docs/android-port.md`](../docs/android-port.md) for what remains.

## Layout

- `app/` — Gradle module (GameActivity shell, adapted from MostafaXS1/artcraft-android, MIT).
- `rust/` — standalone cdylib; exports `android_main` and runs an eframe/egui shell.
- Kept outside `native/` on purpose: the host workspace and its CI stay untouched.

## Build

CI (`.github/workflows/android.yml`) is the supported path:

1. `cargo ndk -t arm64-v8a -p 24 -o app/src/main/jniLibs build --release --manifest-path rust/Cargo.toml`
2. `gradle assembleDebug`
3. Install `app/build/outputs/apk/debug/app-debug.apk`.

Locally you need Android SDK + NDK 27, `cargo-ndk`, JDK 17+ and Gradle 8.9. The APK is
debug-signed; release signing belongs in repository secrets, never in the repo.

## Licences

`android/NOTICE` carries the MIT notice for the borrowed Gradle/Java shell; the crate itself is
Apache-2.0 like the rest of the port.
