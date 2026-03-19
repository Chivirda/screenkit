use anyhow::{Context, Result};
use eframe::egui;
use image::ImageFormat;
use rfd::FileDialog;
use screenkit_core::{AppSettings, CaptureService, ImageAsset, SettingsStore};
use screenkit_platform::{PlatformScreenCapture, PlatformSettingsStore};
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;

fn main() -> Result<()> {
    init_tracing();

    let store = PlatformSettingsStore::new().context("failed to initialize settings store")?;
    let settings = store.load().context("failed to load settings")?;

    info!("starting ScreenKit");

    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([settings.window.width, settings.window.height])
        .with_min_inner_size([960.0, 640.0]);

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "ScreenKit",
        options,
        Box::new(move |_cc| Ok(Box::new(ScreenKitApp::new(settings, store)))),
    )
    .map_err(|error| anyhow::anyhow!("failed to run native app: {error}"))
}

fn init_tracing() {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .try_init();
}

struct ScreenKitApp {
    settings: AppSettings,
    settings_store: PlatformSettingsStore,
    capture_service: CaptureService<PlatformScreenCapture>,
    latest_capture: Option<ImageAsset>,
    preview_texture: Option<egui::TextureHandle>,
    last_save_error: Option<String>,
    last_capture_error: Option<String>,
}

impl ScreenKitApp {
    fn new(settings: AppSettings, settings_store: PlatformSettingsStore) -> Self {
        Self {
            settings,
            settings_store,
            capture_service: CaptureService::new(PlatformScreenCapture::new()),
            latest_capture: None,
            preview_texture: None,
            last_save_error: None,
            last_capture_error: None,
        }
    }

    fn persist_settings(&mut self) {
        if let Err(error) = self.settings_store.save(&self.settings) {
            let message = error.to_string();
            error!(%message, "failed to persist settings");
            self.last_save_error = Some(message);
        } else {
            self.last_save_error = None;
        }
    }

    fn capture_full_screen(&mut self, ctx: &egui::Context) {
        match self.capture_service.capture_full_screen() {
            Ok(image) => {
                self.preview_texture = Some(load_texture(ctx, &image));
                self.latest_capture = Some(image);
                self.last_capture_error = None;
            }
            Err(error) => {
                let message = error.to_string();
                warn!(%message, "full-screen capture failed");
                self.last_capture_error = Some(message);
            }
        }
    }

    fn save_capture_png(&mut self) {
        if self.latest_capture.is_none() {
            return;
        }

        let mut dialog = FileDialog::new()
            .add_filter("PNG image", &["png"])
            .set_file_name("screenkit-capture.png");

        if let Some(directory) = &self.settings.last_output_dir {
            dialog = dialog.set_directory(directory);
        }

        if let Some(path) = dialog.save_file() {
            if let Some(parent) = path.parent() {
                self.settings.last_output_dir = Some(parent.to_path_buf());
                self.persist_settings();
            }

            let image = self
                .latest_capture
                .as_ref()
                .expect("capture existence was checked before save dialog");

            if let Err(error) = image.pixels.save_with_format(&path, ImageFormat::Png) {
                let message = error.to_string();
                error!(%message, path = %path.display(), "failed to save png capture");
                self.last_save_error = Some(message);
            } else {
                self.last_save_error = None;
            }
        }
    }
}

impl eframe::App for ScreenKitApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let screen_rect = ctx.input(|input| input.content_rect());
        let width = screen_rect.width().max(960.0);
        let height = screen_rect.height().max(640.0);

        if (self.settings.window.width - width).abs() > f32::EPSILON
            || (self.settings.window.height - height).abs() > f32::EPSILON
        {
            self.settings.window.width = width;
            self.settings.window.height = height;
            self.persist_settings();
        }

        let displays = self.capture_service.list_displays().unwrap_or_default();

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("ScreenKit");
                ui.separator();

                if ui.button("Capture Full Screen").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                    std::thread::sleep(std::time::Duration::from_millis(120));
                    self.capture_full_screen(ctx);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }

                if ui
                    .add_enabled(self.latest_capture.is_some(), egui::Button::new("Save PNG"))
                    .clicked()
                {
                    self.save_capture_png();
                }

                ui.separator();
                ui.label(format!("Displays: {}", displays.len()));
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(primary) = displays.iter().find(|display| display.is_primary) {
                ui.label(format!(
                    "Primary display: {} ({}x{})",
                    primary.name, primary.width, primary.height
                ));
            }

            ui.monospace(format!("Settings file: {}", self.settings_store.path().display()));
            ui.label(format!(
                "Last output directory: {}",
                self.settings
                    .last_output_dir
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "not set".to_owned())
            ));

            if let Some(error) = &self.last_capture_error {
                ui.colored_label(egui::Color32::RED, format!("Capture error: {error}"));
            }

            if let Some(error) = &self.last_save_error {
                ui.colored_label(egui::Color32::RED, format!("Save error: {error}"));
            }

            ui.separator();

            if let (Some(image), Some(texture)) = (&self.latest_capture, &self.preview_texture) {
                ui.label(format!("Captured image: {}x{}", image.width, image.height));
                let available = ui.available_size();
                let image_size = egui::vec2(image.width as f32, image.height as f32);
                let scale = (available.x / image_size.x)
                    .min(available.y / image_size.y)
                    .min(1.0);
                let size = image_size * scale.max(0.1);
                ui.image((texture.id(), size));
            } else {
                ui.heading("No screenshot loaded");
                ui.label("Use \"Capture Full Screen\" to capture the primary display and preview it here.");
            }
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist_settings();
    }
}

fn load_texture(ctx: &egui::Context, image: &ImageAsset) -> egui::TextureHandle {
    let color_image = egui::ColorImage::from_rgba_unmultiplied(
        [image.width as usize, image.height as usize],
        image.pixels.as_raw(),
    );

    ctx.load_texture("capture-preview", color_image, egui::TextureOptions::LINEAR)
}
