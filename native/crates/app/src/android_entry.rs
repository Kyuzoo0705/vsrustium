//! Android entry point.
//!
//! `android-activity`'s native-activity glue exports `ANativeActivity_onCreate`, loads this cdylib and calls
//! `android_main` on its own thread. The backend in `gpui_android` owns the event loop; this module only fills in the
//! Android paths (shared media for the profile, the staged runtime for the app tree) and opens the workbench.
//!
//! The extension host and the PTY run in Termux, not here: Android blocks exec of binaries in another app's data
//! directory. `docs/android-port/full-stack.md` describes the loopback bridge.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use exthost::Runtime;
use gpui::{App, Application};

use crate::{AppState, WindowRequest};

/// `Android/media/<package>`: the app's own external storage, readable by Termux after `termux-setup-storage`.
const SHARED: &str = "/sdcard/Android/media/dev.vsrustium.android";

#[unsafe(no_mangle)]
pub extern "C" fn android_main(android_app: android_activity::AndroidApp) {
	gpui_android::init_logger();
	gpui_android::android::jni::install_panic_hook();
	log::info!("android_main: entered");

	let platform = gpui_android::android::jni::init_platform(&android_app);
	log::info!("android_main: platform initialised ({platform:p})");

	if !stage_shared_app() {
		log::warn!("android_main: shared app tree not staged; built-ins stay empty");
	}

	let state = match app_state() {
		Ok(state) => state,
		Err(error) => {
			log::error!("android_main: {error:#}");
			return;
		}
	};
	let shared = match gpui_android::android::jni::shared_platform() {
		Some(shared) => shared,
		None => {
			log::error!("android_main: shared_platform() returned None");
			return;
		}
	};

	Application::with_platform(shared.into_rc()).run(move |cx: &mut App| {
		let extensions_folder = state.user_extensions_folder.clone();
		let user_data = state.user_data.clone();
		cx.set_global(crate::user_data_profile::UserDataProfilesService::load(&user_data, &extensions_folder));
		cx.set_global(state);
		crate::open_window_or_log(WindowRequest::default(), cx);
	});

	log::info!("android_main: Application::run returned");
}

/// First launch: extracts `shared-app.zip` from the APK assets into `Android/media/<package>/app`.
#[cfg(target_os = "android")]
fn stage_shared_app() -> bool {
	use jni::objects::JValue;
	gpui_android::android::jni::with_env(|env| {
		let activity = gpui_android::android::jni::activity(env)?;
		let class = gpui_android::android::jni::find_app_class(env, "dev.gpui.mobile.StageApp")?;
		let staged = env.call_static_method(&class, jni::jni_str!("stage"), jni::jni_sig!("(Landroid/app/Activity;)Z"), &[JValue::Object(&activity)]);
		match staged {
			Ok(value) => value.z().map_err(|error| error.to_string()),
			Err(error) => {
				env.exception_clear();
				Err(error.to_string())
			}
		}
	})
	.unwrap_or(false)
}

/// The Termux runtime, staged from the `android-runtime` release (`android/termux/README.md`).
pub(crate) const TERMUX_HOME: &str = "/data/data/com.termux/files/home/.vsrustium";
pub(crate) const TERMUX_EXTHOST: &str = "/data/data/com.termux/files/home/.vsrustium/exthost";
pub(crate) const TERMUX_APP: &str = "/data/data/com.termux/files/home/.vsrustium/app";

/// The roots the UI reads. The runtime itself lives in Termux home; the pieces the APK must read (`product.json`,
/// built-in extensions) are copied to shared media by the runtime stager, whose symlink-heavy host tree stays in
/// Termux home.
fn app_state() -> anyhow::Result<AppState> {
	let shared = PathBuf::from(SHARED);
	let user_data = shared.join("profile");
	let app_root = shared.join("app");
	let extensions_folder = shared.join("extensions");
	std::fs::create_dir_all(&user_data)?;
	std::fs::create_dir_all(&extensions_folder)?;
	std::fs::create_dir_all(&app_root)?;

	crate::product::load(&app_root, crate::product::is_bundled(&app_root));
	if crate::product::is_stable() {
		config::registry::use_stable_quality();
	}
	crate::encoding_guess::set_app_root(&app_root);

	let builtins = match crate::scan_system_extensions(&app_root) {
		Ok(builtins) => builtins,
		Err(error) => {
			// First start before the runtime is staged: the window opens without built-ins.
			log::warn!("android_main: built-in extensions not staged: {error:#}");
			Vec::new()
		}
	};

	let shared_storage_dir = shared.join("sharedStorage");
	std::fs::create_dir_all(&shared_storage_dir)?;
	let shared_storage = Arc::new(Mutex::new(storage::Storage::open(&shared_storage_dir.join("state.vscdb"))));

	Ok(AppState {
		args: vec!["vsrustium".to_owned()],
		runtime: Runtime::Bun,
		user_data,
		app_root,
		builtins,
		user_extensions_folder: extensions_folder,
		shared_storage,
	})
}
