//! Android has no policy store the workbench reads; upstream has no Android port either.

/// Nothing to watch.
pub const WATCHED_PATH: &str = "";

pub fn watch_policy_changes(_path: &str, _on_change: impl Fn() + Send + 'static) {}
