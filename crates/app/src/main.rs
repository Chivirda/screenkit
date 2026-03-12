use anyhow::{Context, Result};
use eframe::egui;
use screenkit_core::{AppSettings, SettingsStore};
use screenkit_platform::PlatformSettingsStore;
use tracing::{error, info};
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
    last_save_error: Option<String>,
}

impl ScreenKitApp {
    fn new(settings: AppSettings, settings_store: PlatformSettingsStore) -> Self {
        Self {
            settings,
            settings_store,
            last_save_error: None,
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

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("ScreenKit");
                ui.separator();
                ui.label("Phase 0 foundation");
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Workspace initialized");
            ui.label("The application skeleton is running with persisted settings.");
            ui.separator();
            ui.monospace(format!(
                "Settings file: {}",
                self.settings_store.path().display()
            ));

            if let Some(path) = &self.settings.last_output_dir {
                ui.label(format!("Last output directory: {}", path.display()));
            } else {
                ui.label("Last output directory: not set");
            }

            if let Some(error) = &self.last_save_error {
                ui.separator();
                ui.colored_label(egui::Color32::RED, format!("Settings save error: {error}"));
            }
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist_settings();
    }
}
