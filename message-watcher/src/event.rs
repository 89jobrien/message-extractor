use message_extractor::{Provider, SimpleMessage};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageEvent {
    provider: Provider,
    file_path: String,
    message: SimpleMessage,
}

impl MessageEvent {
    pub fn new(provider: Provider, file_path: String, message: SimpleMessage) -> Self {
        Self {
            provider,
            file_path,
            message,
        }
    }

    pub fn provider(&self) -> Provider {
        self.provider
    }

    pub fn file_path(&self) -> &str {
        &self.file_path
    }

    pub fn message(&self) -> &SimpleMessage {
        &self.message
    }
}
