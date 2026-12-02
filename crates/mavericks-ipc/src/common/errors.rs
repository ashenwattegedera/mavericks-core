use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum IpcError {
    #[error("unsupported schema version {found}, expected {expected}")]
    UnsupportedSchemaVersion { expected: u32, found: u32 },

    #[error("invalid identifier: {0}")]
    InvalidIdentifier(String),
}
