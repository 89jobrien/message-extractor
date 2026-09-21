//! Extracts role, content, and timestamps from Codex JSONL sessions.

use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::parsing_helpers::{parse_rfc3339_timestamp, parse_standard_role};
use crate::types::{Provider, SimpleMessage};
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
    let role_str = value.get("role")?.as_str()?;
    let role = parse_standard_role(role_str)?;
    let content = value.get("content")?.as_str()?.to_string();
    let timestamp = parse_rfc3339_timestamp(value, "timestamp");

    Some(SimpleMessage {
        role,
        content,
        timestamp,
    })
}
