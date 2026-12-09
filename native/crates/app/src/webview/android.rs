//! No embedded browser on Android: `supported()` is false, so extensions' webviews, notebooks' output view and the
//! welcome page's media stay non-native (upstream's fallbacks draw). The types exist so the shared workbench code builds.

use std::rc::Rc;

use gpui::{Bounds, Pixels, Window};

pub use std::rc::Rc as Retained;

pub fn supported() -> bool {
    false
}

pub fn place(_view: &View, _window: &Window, _bounds: Bounds<Pixels>) {}

pub type View = Rc<Host>;

/// The view a webview would own; nothing to hold without a browser.
pub struct Host;

pub(super) struct Native;

impl Native {
    pub(super) fn new(_window: &Window, _resources: Rc<super::Resources>, _url: String) -> Self {
        Native
    }

    fn evaluate(&self, _script: &str) {}

    fn view(&self) -> View {
        Rc::new(Host)
    }

    fn hide(&self) {}

    fn take_keyboard(&self) {}

    fn release_keyboard(&self) {}

    fn has_keyboard(&self) -> bool {
        false
    }

    fn clipboard_command(&self, _command: &str) {}

    fn open_inspector(&self) {}
}

pub struct ClipView;

impl ClipView {
    pub fn hide(&self) {}

    pub fn remove(&self) {}

    pub fn new(_window: &Window, _webview: &super::Webview) -> Retained<Self> {
        Rc::new(ClipView)
    }

    pub fn place(&self, _webview: &View, _window: &Window, _bounds: Bounds<Pixels>, _webview_frame: Bounds<Pixels>, _hit_rects: Vec<Bounds<Pixels>>, _hole: Option<Bounds<Pixels>>) {}
}
