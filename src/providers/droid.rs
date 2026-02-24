use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::types::{MessageRole, Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;
use tokio::fs;

pub struct DroidExtractor;

#[async_trait]
impl MessageExtractor for DroidExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        let content = fs::read_to_string(session_path).await?;
        let json: Value = serde_json::from_str(&content)?;

        let mut messages = Vec::new();

        if let Some(messages_array) = json.get("messages").and_then(|m| m.as_array()) {
            for item in messages_array {
                if let Some(msg) = parse_droid_message(item) {
                    messages.push(msg);
                }
            }
        }

        Ok(messages)
    }

    fn provider(&self) -> Provider {
        Provider::Droid
    }
}

fn parse_droid_message(value: &Value) -> Option<SimpleMessage> {
    let role_str = value.get("role")?.as_str()?;
    let role = match role_str {
        "user" => MessageRole::User,
        "assistant" => MessageRole::Assistant,
        "system" => MessageRole::System,
        _ => return None,
    };

    let content = value.get("content")?.as_str()?.to_string();

    let timestamp = value
        .get("timestamp")
        .and_then(|t| t.as_str())
        .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
        .map(|t| t.with_timezone(&chrono::Utc));

    Some(SimpleMessage {
        role,
        content,
        timestamp,
    })
}
