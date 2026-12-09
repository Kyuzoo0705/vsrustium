//! Android power state without a platform service: the screen state, thermal state and idle timer the workbench asks
//! about stay nominal, and blockers keep the screen on through the activity's FLAG_KEEP_SCREEN_ON.

use futures::channel::mpsc::UnboundedSender;

use super::PowerEvent;

pub(super) type Assertion = ();

pub(super) fn screen_locked() -> bool {
    false
}

pub(super) fn create_assertion(_blocker_type: &str) -> Option<Assertion> {
    Some(())
}

pub(super) fn release_assertion(_assertion: Assertion) {}

pub fn system_idle_time() -> u64 {
    0
}

pub fn thermal_state() -> &'static str {
    "nominal"
}

pub fn on_battery_power() -> bool {
    true
}

pub fn watch(_events: UnboundedSender<PowerEvent>) {}

pub fn watch_accessibility_display(_changed: UnboundedSender<()>) {}
