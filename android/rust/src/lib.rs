//! VSRustium Android bootstrap shell.
//!
//! Milestone 0: proves the GitHub Actions -> cargo-ndk -> Gradle -> APK pipeline and
//! touch input on device. The workbench itself needs the GPUI Android backend
//! described in docs/android-port.md; this crate is replaced by it, not extended.

#[cfg(target_os = "android")]
use android_activity::AndroidApp;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("VSRustium"),
    );
    std::panic::set_hook(Box::new(|info| log::error!("panic: {info}")));

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        // eframe hands this to winit's event loop (with_android_app).
        android_app: Some(app),
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("VSRustium")
            .with_app_id("dev.vsrustium.android"),
        persist_window: false,
        ..Default::default()
    };

    if let Err(error) = eframe::run_native(
        "VSRustium",
        options,
        Box::new(|cc| Ok(Box::new(Shell::new(cc)))),
    ) {
        log::error!("VSRustium shell stopped: {error}");
    }
}

struct Shell {
    taps: Vec<(f32, f32)>,
}

impl Shell {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(eframe::egui::Visuals::dark());
        Self { taps: Vec::new() }
    }
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        use eframe::egui::{pos2, Color32, RichText};

        let pressed = ctx.input(|i| i.pointer.primary_pressed().then(|| i.pointer.interact_pos()).flatten());
        if let Some(pos) = pressed {
            self.taps.push((pos.x, pos.y));
            if self.taps.len() > 64 {
                self.taps.remove(0);
            }
        }

        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(RichText::new("VSRustium · Android bootstrap").strong());
            ui.label("Touch the canvas. This APK exists to prove the build pipeline, not the workbench.");
            ui.label(format!("taps: {}", self.taps.len()));
            ui.add_space(8.0);

            let (response, painter) =
                ui.allocate_painter(ui.available_size(), eframe::egui::Sense::click_and_drag());
            let origin = response.rect.min;
            painter.rect_filled(response.rect, 8.0, Color32::from_rgb(24, 24, 28));
            for (index, (x, y)) in self.taps.iter().enumerate() {
                let radius = 6.0 + (index % 3) as f32 * 3.0;
                painter.circle_filled(pos2(*x, *y), radius, Color32::from_rgb(90, 160, 255));
            }
            let _ = origin;
        });
    }
}
