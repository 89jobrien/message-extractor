use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::parsing_helpers::parse_json_array_file;
use crate::types::{MessageRole, Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;

pub struct CursorExtractor;

#[async_trait]
impl MessageExtractor for CursorExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        // Use the common JSON array parser helper
        parse_json_array_file(session_path, "conversation", parse_cursor_message).await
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
        .and_then(serde_json::Value::as_i64)
        .and_then(chrono::DateTime::from_timestamp_millis)
        .map(|t| t.with_timezone(&chrono::Utc));

    Some(SimpleMessage {
        role,
        content,
        timestamp,
    })
}
