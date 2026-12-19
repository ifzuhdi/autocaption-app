use serde::Serialize;

/// Every failure the owner can see: what went wrong and what to do next.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AppError {
    pub kind: ErrorKind,
    pub message: String,
    pub action: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
pub enum ErrorKind {
    FileMissing,
    NotAVideo,
    Unsupported,
    ToolMissing,
    CannotSave,
    Transcription,
    Export,
    DiskSpace,
    Cancelled,
    Internal,
}

impl AppError {
    pub fn new(kind: ErrorKind, message: impl Into<String>, action: impl Into<String>) -> Self {
        Self { kind, message: message.into(), action: action.into() }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.message, self.action)
    }
}
impl std::error::Error for AppError {}

pub type Result<T> = std::result::Result<T, AppError>;
