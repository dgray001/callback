use std::fmt::{Display, Formatter};

#[derive(Debug, uniffi::Error)]
pub enum CallbackError {
    Sqlite { reason: String },
    Io { reason: String },
    Document { reason: String },
    InvalidSecretKey,
}

impl Display for CallbackError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sqlite { reason } => write!(formatter, "sqlite: {reason}"),
            Self::Io { reason } => write!(formatter, "io: {reason}"),
            Self::Document { reason } => write!(formatter, "document: {reason}"),
            Self::InvalidSecretKey => write!(formatter, "secret key must be 32 bytes"),
        }
    }
}

impl std::error::Error for CallbackError {}

impl From<rusqlite::Error> for CallbackError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite {
            reason: error.to_string(),
        }
    }
}

impl From<std::io::Error> for CallbackError {
    fn from(error: std::io::Error) -> Self {
        Self::Io {
            reason: error.to_string(),
        }
    }
}

impl From<automerge::AutomergeError> for CallbackError {
    fn from(error: automerge::AutomergeError) -> Self {
        Self::Document {
            reason: error.to_string(),
        }
    }
}
