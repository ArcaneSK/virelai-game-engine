// crates/virelai_core/src/error.rs
use std::fmt;

/// All Virelai engine errors.
#[derive(Debug)]
pub enum VirelaiError {
    /// Rendering subsystem error.
    Render(String),
    /// Asset loading / pipeline error.
    Asset(String),
    /// Scene loading or validation error.
    Scene(String),
    /// Script execution error.
    Script(String),
    /// Audio subsystem error.
    Audio(String),
    /// IO error wrapper.
    Io(std::io::Error),
    /// Generic error with message.
    Other(String),
}

impl fmt::Display for VirelaiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Render(msg) => write!(f, "Render error: {msg}"),
            Self::Asset(msg) => write!(f, "Asset error: {msg}"),
            Self::Scene(msg) => write!(f, "Scene error: {msg}"),
            Self::Script(msg) => write!(f, "Script error: {msg}"),
            Self::Audio(msg) => write!(f, "Audio error: {msg}"),
            Self::Io(err) => write!(f, "IO error: {err}"),
            Self::Other(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for VirelaiError {}

impl From<std::io::Error> for VirelaiError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

/// Convenience Result alias.
pub type VirelaiResult<T> = Result<T, VirelaiError>;
