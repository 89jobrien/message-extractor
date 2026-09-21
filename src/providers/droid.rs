//! Extracts messages from Droid's keyed JSON message arrays.

use crate::error::Result;
use crate::extractor::MessageExtractor;
use crate::parsing_helpers::{
    parse_json_array_auto_file, parse_rfc3339_timestamp, parse_standard_role,
};
use crate::types::{Provider, SimpleMessage};
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;

pub struct DroidExtractor;

#[async_trait]
impl MessageExtractor for DroidExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        parse_json_array_auto_file(session_path, "messages", parse_droid_message).await
    }

    fn provider(&self) -> Provider {
        Provider::Droid
    }
}

fn parse_droid_message(value: &Value) -> Option<SimpleMessage> {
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
