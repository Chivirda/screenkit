use anyhow::{Result, anyhow};

use crate::{CaptureTarget, ImageAsset};

#[derive(Debug, Clone)]
pub struct DisplayInfo {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub id: String,
    pub title: String,
}

pub trait ScreenCaptureBackend: Send + Sync {
    fn list_displays(&self) -> Result<Vec<DisplayInfo>>;
    fn list_windows(&self) -> Result<Vec<WindowInfo>>;
    fn capture(&self, target: &CaptureTarget) -> Result<ImageAsset>;
}

pub struct CaptureService<B> {
    backend: B,
}

impl<B> CaptureService<B>
where
    B: ScreenCaptureBackend,
{
    pub fn new(backend: B) -> Self {
        Self { backend }
    }

    pub fn list_displays(&self) -> Result<Vec<DisplayInfo>> {
        self.backend.list_displays()
    }

    pub fn capture_full_screen(&self) -> Result<ImageAsset> {
        let displays = self.backend.list_displays()?;
        let display = displays
            .iter()
            .find(|display| display.is_primary)
            .cloned()
            .or_else(|| displays.into_iter().next())
            .ok_or_else(|| anyhow!("no displays available for capture"))?;

        self.backend.capture(&CaptureTarget::FullScreen {
            display_id: display.id,
        })
    }

    pub fn capture_target(&self, target: &CaptureTarget) -> Result<ImageAsset> {
        self.backend.capture(target)
    }
}
