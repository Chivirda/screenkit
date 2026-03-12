use std::fs;
use std::path::{Path, PathBuf};

use screenkit_core::{
    AppSettings, ScreenkitError, ScreenkitResult, SettingsStore, parse_settings, serialize_settings,
};
use tracing::warn;

use crate::common::paths;

#[derive(Debug, Clone)]
pub struct PlatformSettingsStore {
    path: PathBuf,
}

impl PlatformSettingsStore {
    pub fn new() -> ScreenkitResult<Self> {
        Ok(Self {
            path: paths::settings_file()?,
        })
    }
}

impl SettingsStore for PlatformSettingsStore {
    fn load(&self) -> ScreenkitResult<AppSettings> {
        match fs::read_to_string(&self.path) {
            Ok(raw) => parse_settings(&raw),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(AppSettings::default()),
            Err(error) => Err(ScreenkitError::Settings(error.to_string())),
        }
    }

    fn save(&self, settings: &AppSettings) -> ScreenkitResult<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| ScreenkitError::Settings(error.to_string()))?;
        } else {
            warn!("settings path has no parent directory");
        }

        let raw = serialize_settings(settings)?;
        fs::write(&self.path, raw).map_err(|error| ScreenkitError::Settings(error.to_string()))
    }

    fn path(&self) -> &Path {
        &self.path
    }
}
