use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::types::{MessageRole, Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;
use tokio::fs;

pub struct CopilotExtractor;

#[async_trait]
impl MessageExtractor for CopilotExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        // Copilot uses JSON files instead of JSONL
        let content = fs::read_to_string(session_path).await?;
        let json: Value = serde_json::from_str(&content)?;

        let mut messages = Vec::new();

        if let Some(history) = json.get("history").and_then(|h| h.as_array()) {
            for item in history {
                if let Some(msg) = parse_copilot_message(item) {
                    messages.push(msg);
                }
            }
        }

        Ok(messages)
    }

    fn provider(&self) -> Provider {
        Provider::Copilot
    }
}

fn parse_copilot_message(value: &Value) -> Option<SimpleMessage> {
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
        .and_then(serde_json::Value::as_i64)
        .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
        .map(|t| t.with_timezone(&chrono::Utc));

    Some(SimpleMessage {
        role,
        content,
        timestamp,
    })
}
