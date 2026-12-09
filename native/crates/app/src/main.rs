//! The desktop entry point. Android enters through `android_main` in the library (`src/android_entry.rs`); its
//! binary is not used there, but `cargo check`/`cargo build -p app` still compile this target.

#[cfg(not(target_os = "android"))]
fn main() -> anyhow::Result<()> {
    vsrustium_android::desktop_main()
}

#[cfg(target_os = "android")]
fn main() {}
