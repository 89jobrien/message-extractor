use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::types::{MessageRole, Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader};

pub struct CodexExtractor;

#[async_trait]
impl MessageExtractor for CodexExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        let file = File::open(session_path).await?;
        let reader = BufReader::new(file);
        let mut lines = reader.lines();
        let mut messages = Vec::new();

        while let Some(line) = lines.next_line().await? {
            if let Ok(value) = serde_json::from_str::<Value>(&line)
                && let Some(msg) = parse_codex_message(&value)
            {
                messages.push(msg);
            }
        }

        Ok(messages)
    }

    fn provider(&self) -> Provider {
        Provider::Codex
    }
}

fn parse_codex_message(value: &Value) -> Option<SimpleMessage> {
    // Codex typically uses "role" and "content" fields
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
