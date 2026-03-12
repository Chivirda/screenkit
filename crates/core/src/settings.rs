use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{ScreenkitError, ScreenkitResult};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WindowSettings {
    pub width: f32,
    pub height: f32,
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            width: 1280.0,
            height: 800.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppSettings {
    pub window: WindowSettings,
    pub last_output_dir: Option<PathBuf>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            window: WindowSettings::default(),
            last_output_dir: None,
        }
    }
}

pub trait SettingsStore: Send + Sync {
    fn load(&self) -> ScreenkitResult<AppSettings>;
    fn save(&self, settings: &AppSettings) -> ScreenkitResult<()>;
    fn path(&self) -> &Path;
}

pub fn parse_settings(raw: &str) -> ScreenkitResult<AppSettings> {
    toml::from_str(raw).map_err(|error| ScreenkitError::Settings(error.to_string()))
}

pub fn serialize_settings(settings: &AppSettings) -> ScreenkitResult<String> {
    toml::to_string_pretty(settings).map_err(|error| ScreenkitError::Settings(error.to_string()))
}
