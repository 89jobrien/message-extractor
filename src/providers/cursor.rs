//! Extracts messages from Cursor's keyed JSON conversation arrays.

use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::parsing_helpers::{
    parse_json_array_auto_file, parse_standard_role, parse_unix_millis_timestamp,
};
use crate::types::{Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;

pub struct CursorExtractor;

#[async_trait]
impl MessageExtractor for CursorExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        parse_json_array_auto_file(session_path, "conversation", parse_cursor_message).await
    }

    fn provider(&self) -> Provider {
        Provider::Cursor
    }
}

fn parse_cursor_message(value: &Value) -> Option<SimpleMessage> {
    let role_str = value.get("role")?.as_str()?;
    let role = parse_standard_role(role_str)?;
    let content = value.get("message")?.as_str()?.to_string();
    let timestamp = parse_unix_millis_timestamp(value, "timestamp");

    Some(SimpleMessage {
        role,
        content,
        timestamp,
    })
}
