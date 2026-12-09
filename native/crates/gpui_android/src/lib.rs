//! Android platform backend for GPUI.
//!
//! Vendored from [gpui-mobile](https://github.com/itsbalamurali/gpui-mobile) (tri-licensed GPL-3.0/AGPL-3.0/Apache-2.0;
//! used here under Apache-2.0) and repointed at the vendored `gpui-fast` fork. Android renders through the fork's
//! `gpui_wgpu` (Vulkan, GLES fallback); touch, IME, safe areas and accessibility come from gpui-mobile.
#![cfg(target_os = "android")]

pub use gpui;

pub mod android;
pub mod momentum;
pub mod platform_view;
pub mod target_platform;

mod fling_guard;
mod frame_demand;
mod frame_pacer;

pub use android::{current_platform, init_logger, AndroidPlatform};
pub use target_platform::{target_platform, TargetPlatform, DEFAULT_PLATFORM};

// ── system chrome ────────────────────────────────────────────────────────────

/// Controls the appearance of the device status bar text and icons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusBarContentStyle {
	/// White text/icons — use on dark backgrounds.
	Light,
	/// Dark text/icons — use on light backgrounds.
	#[default]
	Dark,
}

/// Configures the system chrome (status bar and navigation bar) appearance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SystemChromeStyle {
	pub status_bar_color: Option<u32>,
	pub status_bar_style: StatusBarContentStyle,
	pub navigation_bar_color: Option<u32>,
}

impl Default for SystemChromeStyle {
	fn default() -> Self {
		Self { status_bar_color: None, status_bar_style: StatusBarContentStyle::Dark, navigation_bar_color: None }
	}
}

pub fn set_system_chrome(style: &SystemChromeStyle) {
	apply_system_chrome(style, None);
}

pub fn set_system_chrome_with_navigation_bar_style(style: &SystemChromeStyle, navigation_bar_style: StatusBarContentStyle) {
	apply_system_chrome(style, Some(navigation_bar_style));
}

fn apply_system_chrome(style: &SystemChromeStyle, navigation_bar_style: Option<StatusBarContentStyle>) {
	android::jni::set_system_chrome_with_navigation_bar_style(style, navigation_bar_style);
}

// ── text input ───────────────────────────────────────────────────────────────

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

type TextInputCallbackFn = Box<dyn FnMut(&str)>;

/// Set when keyboard text arrived outside GPUI's entity system; the frame callbacks force a render.
pub static TEXT_INPUT_DIRTY: AtomicBool = AtomicBool::new(false);

pub(crate) fn mark_text_input_dirty() {
	TEXT_INPUT_DIRTY.store(true, Ordering::Release);
	android::frame_source::wake();
}

thread_local! {
	static TEXT_INPUT_CALLBACK: RefCell<Option<TextInputCallbackFn>> = const { RefCell::new(None) };
}

pub fn set_text_input_callback(callback: Option<TextInputCallbackFn>) {
	TEXT_INPUT_CALLBACK.with(|cb| *cb.borrow_mut() = callback);
}

/// Returns true if a callback handled the text.
pub fn dispatch_text_input(text: &str) -> bool {
	TEXT_INPUT_CALLBACK.with(|cb| {
		if let Some(callback) = cb.borrow_mut().as_mut() {
			callback(text);
			mark_text_input_dirty();
			true
		} else {
			false
		}
	})
}

// ── software keyboard ────────────────────────────────────────────────────────

/// Maps to Android's `InputType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyboardType {
	#[default]
	Default,
	EmailAddress,
	Phone,
	NumberPad,
	URL,
	Decimal,
}

pub fn show_keyboard() {
	show_keyboard_with_type(KeyboardType::Default);
}

pub fn show_keyboard_with_type(keyboard_type: KeyboardType) {
	android::jni::show_keyboard_android(keyboard_type);
}

pub fn hide_keyboard() {
	android::jni::hide_keyboard_android();
}

// ── keyboard height ──────────────────────────────────────────────────────────

/// Current keyboard height in logical points, stored as `f32` bits.
pub static KEYBOARD_HEIGHT_BITS: AtomicU32 = AtomicU32::new(0);

pub fn keyboard_height() -> f32 {
	f32::from_bits(KEYBOARD_HEIGHT_BITS.load(Ordering::Relaxed))
}

pub fn set_keyboard_height(height: f32) {
	let prev = f32::from_bits(KEYBOARD_HEIGHT_BITS.load(Ordering::Relaxed));
	if (prev - height).abs() > 0.5 {
		KEYBOARD_HEIGHT_BITS.store(height.to_bits(), Ordering::Release);
		mark_text_input_dirty();
	}
}


