//! Defines the sanitized message event sent to API and SSE clients.

use crate::types::SanitizedPath;
use message_extractor::{Provider, SimpleMessage};
use serde::{Deserialize, Serialize};

/// Message event broadcast to SSE clients
///
/// Uses `SanitizedPath` to ensure file paths are safe for logging/display
/// and cannot be accidentally mixed with raw `PathBuf` values.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageEvent {
    provider: Provider,
    file_path: SanitizedPath,
    message: SimpleMessage,
}

impl MessageEvent {
    /// Creates an event for an extracted message and its sanitized source path.
    pub fn new(
        provider: Provider,
        file_path: impl Into<SanitizedPath>,
        message: SimpleMessage,
    ) -> Self {
        Self {
            provider,
            file_path: file_path.into(),
            message,
        }
    }

    /// Returns the provider that produced the message.
    pub const fn provider(&self) -> Provider {
        self.provider
    }

    /// Returns the sanitized source file path.
    pub fn file_path(&self) -> &str {
        self.file_path.as_str()
    }

    /// Returns the extracted message payload.
    pub const fn message(&self) -> &SimpleMessage {
        &self.message
    }
}
