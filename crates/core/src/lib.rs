pub mod error;
pub mod settings;

pub use error::{ScreenkitError, ScreenkitResult};
pub use settings::{AppSettings, SettingsStore, parse_settings, serialize_settings};
