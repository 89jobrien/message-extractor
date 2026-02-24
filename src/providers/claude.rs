use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::types::{MessageRole, Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader};

pub struct ClaudeExtractor;

#[async_trait]
impl MessageExtractor for ClaudeExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        let file = File::open(session_path).await?;
        let reader = BufReader::new(file);
        let mut lines = reader.lines();
        let mut messages = Vec::new();

        while let Some(line) = lines.next_line().await? {
            if let Ok(value) = serde_json::from_str::<Value>(&line)
                && let Some(msg) = parse_claude_message(&value)
            {
                messages.push(msg);
            }
        }

        Ok(messages)
    }

    fn provider(&self) -> Provider {
        Provider::Claude
    }
}

fn parse_claude_message(value: &Value) -> Option<SimpleMessage> {
    let msg_type = value.get("type")?.as_str()?;
    if msg_type != "user" && msg_type != "assistant" {
        return None;
    }

    let content = extract_content(value.get("message")?.get("content")?)?;
    let role = match msg_type {
        "user" => MessageRole::User,
        "assistant" => MessageRole::Assistant,
        _ => return None,
    };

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

fn extract_content(content: &Value) -> Option<String> {
    match content {
        Value::String(s) => Some(s.clone()),
        Value::Array(blocks) => {
            let text: Vec<String> = blocks
                .iter()
                .filter_map(|block| block.get("text")?.as_str())
                .map(String::from)
                .collect();
            Some(text.join("\n"))
        }
        _ => None,
    }
}
