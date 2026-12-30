
use eframe::egui;

#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info),
    );

    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    if let Err(error) = eframe::run_native(
        "WinComp",
        options,
        Box::new(|_cc| Ok(Box::new(WinCompApp))),
    ) {
        log::error!("WinComp startup failed: {error}");
    }
}

struct WinCompApp;

impl eframe::App for WinCompApp {
    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {
        egui::CentralPanel::default().show(ui.ctx(), |ui| {
            ui.heading("WinComp");
            ui.label("Windows Compatibility Launcher");

            ui.separator();

            ui.label("Runtime: Not initialized");
            ui.label("Architecture: ARM64");

            ui.add_space(16.0);

            if ui.button("Launch Game").clicked() {
                log::info!("Launch Game clicked");
            }

            if ui.button("Settings").clicked() {
                log::info!("Settings clicked");
            }
        });
    }
}
