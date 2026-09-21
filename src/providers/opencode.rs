//! Extracts role, content, and creation time from `OpenCode` JSONL sessions.

use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::parsing_helpers::{parse_jsonl_file, parse_rfc3339_timestamp, parse_standard_role};
use crate::types::{Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;

pub struct OpenCodeExtractor;

#[async_trait]
impl MessageExtractor for OpenCodeExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        parse_jsonl_file(session_path, parse_opencode_message).await
    }

    fn provider(&self) -> Provider {
        Provider::OpenCode
    }
}

fn parse_opencode_message(value: &Value) -> Option<SimpleMessage> {
    let role_str = value.get("role")?.as_str()?;
    let role = parse_standard_role(role_str)?;
    let content = value.get("content")?.as_str()?.to_string();
    let timestamp = parse_rfc3339_timestamp(value, "created_at");

    Some(SimpleMessage {
        role,
        content,
        timestamp,
    })
}
