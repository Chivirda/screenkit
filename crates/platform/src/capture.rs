use std::panic::{AssertUnwindSafe, catch_unwind};
use std::{env, fs};

use anyhow::{Context, Result, anyhow};
use ashpd::desktop::screenshot::Screenshot;
use image::RgbaImage;
use screenshots::Screen;
use url::Url;

use screenkit_core::{CaptureTarget, DisplayInfo, ImageAsset, ScreenCaptureBackend, WindowInfo};

#[derive(Debug, Clone)]
pub struct PlatformScreenCapture {
    backend: LinuxCaptureBackend,
}

#[derive(Debug, Clone, Copy)]
enum LinuxCaptureBackend {
    WaylandPortal,
    X11Direct,
}

impl PlatformScreenCapture {
    pub fn new() -> Self {
        Self {
            backend: detect_backend(),
        }
    }
}

impl Default for PlatformScreenCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl ScreenCaptureBackend for PlatformScreenCapture {
    fn list_displays(&self) -> Result<Vec<DisplayInfo>> {
        match self.backend {
            LinuxCaptureBackend::WaylandPortal => Ok(vec![DisplayInfo {
                id: "portal:default".to_owned(),
                name: "Desktop Portal".to_owned(),
                width: 0,
                height: 0,
                is_primary: true,
            }]),
            LinuxCaptureBackend::X11Direct => list_x11_displays(),
        }
    }

    fn list_windows(&self) -> Result<Vec<WindowInfo>> {
        Ok(Vec::new())
    }

    fn capture(&self, target: &CaptureTarget) -> Result<ImageAsset> {
        match (&self.backend, target) {
            (LinuxCaptureBackend::WaylandPortal, CaptureTarget::FullScreen { .. }) => {
                capture_with_portal()
            }
            (LinuxCaptureBackend::X11Direct, CaptureTarget::FullScreen { display_id }) => {
                capture_x11_display(display_id)
            }
            (_, CaptureTarget::Window { .. }) => Err(anyhow!("window capture is not implemented yet")),
            (_, CaptureTarget::Region { .. }) => Err(anyhow!("region capture is not implemented yet")),
        }
    }
}

fn detect_backend() -> LinuxCaptureBackend {
    let session_type = env::var("XDG_SESSION_TYPE").unwrap_or_default();
    let has_wayland = env::var_os("WAYLAND_DISPLAY").is_some() || session_type.eq_ignore_ascii_case("wayland");

    if has_wayland {
        LinuxCaptureBackend::WaylandPortal
    } else {
        LinuxCaptureBackend::X11Direct
    }
}

fn list_x11_displays() -> Result<Vec<DisplayInfo>> {
    let screens = safe_screen_call(Screen::all)?;
    let mut displays = Vec::with_capacity(screens.len());

    for (index, screen) in screens.iter().enumerate() {
        let display_info = screen.display_info;
        displays.push(DisplayInfo {
            id: display_info.id.to_string(),
            name: format!("Display {}", index + 1),
            width: display_info.width,
            height: display_info.height,
            is_primary: index == 0,
        });
    }

    Ok(displays)
}

fn capture_x11_display(display_id: &str) -> Result<ImageAsset> {
    let screen = safe_screen_call(Screen::all)?
        .into_iter()
        .find(|screen| screen.display_info.id.to_string() == display_id)
        .ok_or_else(|| anyhow!("display {display_id} not found"))?;

    let captured = safe_screen_call(|| screen.capture())?;
    let width = captured.width();
    let height = captured.height();
    let rgba = bgra_to_rgba(width, height, captured.into_raw())?;

    Ok(ImageAsset {
        width,
        height,
        pixels: rgba,
    })
}

fn capture_with_portal() -> Result<ImageAsset> {
    let response = pollster::block_on(async {
        Screenshot::request()
            .modal(true)
            .interactive(false)
            .send()
            .await?
            .response()
    })
    .context("portal screenshot request failed")?;

    let uri = response.uri().to_string();
    let path = file_uri_to_path(&uri)?;
    let bytes = fs::read(&path).with_context(|| format!("failed to read portal screenshot {}", path.display()))?;
    let decoded = image::load_from_memory(&bytes)
        .context("portal screenshot returned an unreadable image")?
        .into_rgba8();

    Ok(ImageAsset {
        width: decoded.width(),
        height: decoded.height(),
        pixels: decoded,
    })
}

fn file_uri_to_path(uri: &str) -> Result<std::path::PathBuf> {
    let url = Url::parse(uri).with_context(|| format!("invalid screenshot URI: {uri}"))?;
    url.to_file_path()
        .map_err(|_| anyhow!("portal screenshot URI is not a local file: {uri}"))
}

fn bgra_to_rgba(width: u32, height: u32, mut bytes: Vec<u8>) -> Result<RgbaImage> {
    for pixel in bytes.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }

    RgbaImage::from_raw(width, height, bytes)
        .ok_or_else(|| anyhow!("capture buffer size does not match image dimensions"))
}

fn safe_screen_call<T, E, F>(operation: F) -> Result<T>
where
    F: FnOnce() -> std::result::Result<T, E>,
    E: std::fmt::Display,
{
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(result) => result.map_err(|error| anyhow!(error.to_string())),
        Err(payload) => {
            let panic_message = payload
                .downcast_ref::<&str>()
                .map(|message| (*message).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown panic".to_owned());

            Err(anyhow!(
                "screen capture backend crashed: {panic_message}. On Wayland this usually means the compositor does not support the required protocol."
            ))
        }
    }
}
