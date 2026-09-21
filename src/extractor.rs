//! Defines the provider extractor interface and conversation filtering.

use crate::error::Result;
use crate::types::{MessageRole, Provider, SimpleMessage};
use async_trait::async_trait;
use std::path::Path;

#[async_trait]
pub trait MessageExtractor: Send + Sync {
    /// Extract simple messages from a session file
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>>;

    /// Get the provider this extractor handles
    fn provider(&self) -> Provider;
}

/// Helper function to filter out system messages if desired
pub fn filter_conversation(messages: Vec<SimpleMessage>) -> Vec<SimpleMessage> {
    messages
        .into_iter()
        .filter(|msg| matches!(msg.role, MessageRole::User | MessageRole::Assistant))
        .collect()
}
