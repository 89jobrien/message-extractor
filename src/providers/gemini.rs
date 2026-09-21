//! Extracts text parts from Gemini content histories as conversation messages.

use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::parsing_helpers::parse_json_array_auto_file;
use crate::types::{MessageRole, Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;

pub struct GeminiExtractor;

#[async_trait]
impl MessageExtractor for GeminiExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        parse_json_array_auto_file(session_path, "contents", parse_gemini_message).await
    }

    fn provider(&self) -> Provider {
        Provider::Gemini
    }
}

fn parse_gemini_message(value: &Value) -> Option<SimpleMessage> {
    let role_str = value.get("role")?.as_str()?;
    let role = match role_str {
        "user" => MessageRole::User,
        "model" => MessageRole::Assistant,
        _ => return None,
    };

    // Gemini uses parts array
    let parts = value.get("parts")?.as_array()?;
    let content = parts
        .iter()
        .filter_map(|part| part.get("text")?.as_str())
        .collect::<Vec<_>>()
        .join("\n");

    Some(SimpleMessage {
        role,
        content,
        timestamp: None, // Gemini typically doesn't include timestamps
    })
}
