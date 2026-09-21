//! Defines failures returned while reading and parsing provider sessions.

use crate::types::Provider;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ExtractorError {
    #[error("Failed to read file: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Failed to parse JSON: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Invalid session format: {0}")]
    InvalidFormat(String),

    #[error("Provider not supported: {0:?}")]
    UnsupportedProvider(Provider),
}

pub type Result<T> = std::result::Result<T, ExtractorError>;
