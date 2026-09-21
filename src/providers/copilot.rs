//! Extracts messages from Copilot's keyed JSON history arrays.

use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::parsing_helpers::{
    parse_json_array_auto_file, parse_standard_role, parse_unix_secs_timestamp,
};
use crate::types::{Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;

pub struct CopilotExtractor;

#[async_trait]
impl MessageExtractor for CopilotExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        parse_json_array_auto_file(session_path, "history", parse_copilot_message).await
    }

    fn provider(&self) -> Provider {
        Provider::Copilot
    }
}

fn parse_copilot_message(value: &Value) -> Option<SimpleMessage> {
    let role_str = value.get("role")?.as_str()?;
    let role = parse_standard_role(role_str)?;
    let content = value.get("content")?.as_str()?.to_string();
    let timestamp = parse_unix_secs_timestamp(value, "timestamp");

    Some(SimpleMessage {
        role,
        content,
        timestamp,
    })
}
