use thiserror::Error;

pub type ScreenkitResult<T> = Result<T, ScreenkitError>;

#[derive(Debug, Error)]
pub enum ScreenkitError {
    #[error("settings error: {0}")]
    Settings(String),
}
