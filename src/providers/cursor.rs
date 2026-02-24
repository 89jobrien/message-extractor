use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::types::{MessageRole, Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;
use tokio::fs;

pub struct CursorExtractor;

#[async_trait]
impl MessageExtractor for CursorExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        let content = fs::read_to_string(session_path).await?;
        let json: Value = serde_json::from_str(&content)?;

        let mut messages = Vec::new();

        if let Some(conversation) = json.get("conversation").and_then(|c| c.as_array()) {
            for item in conversation {
                if let Some(msg) = parse_cursor_message(item) {
                    messages.push(msg);
                }
            }
        }

        Ok(messages)
    }

    fn provider(&self) -> Provider {
        Provider::Cursor
    }
}

fn parse_cursor_message(value: &Value) -> Option<SimpleMessage> {
    let role_str = value.get("role")?.as_str()?;
    let role = match role_str {
        "user" => MessageRole::User,
        "assistant" => MessageRole::Assistant,
        "system" => MessageRole::System,
        _ => return None,
    };

    let content = value.get("message")?.as_str()?.to_string();

    let timestamp = value
        .get("timestamp")
        .and_then(|t| t.as_i64())
        .and_then(chrono::DateTime::from_timestamp_millis)
        .map(|t| t.with_timezone(&chrono::Utc));

    Some(SimpleMessage {
        role,
        content,
        timestamp,
    })
}
