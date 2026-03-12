use std::path::PathBuf;

use directories::ProjectDirs;

use screenkit_core::{ScreenkitError, ScreenkitResult};

const QUALIFIER: &str = "io";
const ORGANIZATION: &str = "screenkit";
const APPLICATION: &str = "ScreenKit";

pub fn config_dir() -> ScreenkitResult<PathBuf> {
    let dirs = ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION)
        .ok_or_else(|| ScreenkitError::Settings("unable to resolve config directory".into()))?;
    Ok(dirs.config_dir().to_path_buf())
}

pub fn settings_file() -> ScreenkitResult<PathBuf> {
    Ok(config_dir()?.join("settings.toml"))
}
