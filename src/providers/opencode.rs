use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::parsing_helpers::parse_jsonl_file;
use crate::types::{MessageRole, Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;

pub struct OpenCodeExtractor;

#[async_trait]
impl MessageExtractor for OpenCodeExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        // Use the common JSONL parser helper
        parse_jsonl_file(session_path, parse_opencode_message).await
    }

    fn provider(&self) -> Provider {
        Provider::OpenCode
    }
}

fn parse_opencode_message(value: &Value) -> Option<SimpleMessage> {
    let role_str = value.get("role")?.as_str()?;
    let role = match role_str {
        "user" => MessageRole::User,
        "assistant" => MessageRole::Assistant,
        "system" => MessageRole::System,
        _ => return None,
    };

    let content = value.get("content")?.as_str()?.to_string();

    let timestamp = value
        .get("created_at")
        .and_then(|t| t.as_str())
        .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
        .map(|t| t.with_timezone(&chrono::Utc));

    Some(SimpleMessage {
        role,
        content,
        timestamp,
    })
}
