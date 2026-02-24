//! Common parsing helpers to reduce code duplication
//!
//! This module provides reusable parsing logic for provider extractors.
//! Two common patterns are supported:
//!
//! 1. **JSONL format** (line-by-line JSON): Claude, `OpenCode`, Codex, Droid
//! 2. **JSON array format** (single file with array): Cursor, `Copilot`, Gemini
//!
//! Use the helper functions `parse_jsonl_file` and `parse_json_array_file`
//! in your `MessageExtractor` implementations to avoid code duplication.
//!
//! # Example (JSONL)
//!
//! ```ignore
//! use message_extractor::parsing_helpers::parse_jsonl_file;
//!
//! #[async_trait]
//! impl MessageExtractor for MyExtractor {
//!     async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
//!         parse_jsonl_file(session_path, |json| {
//!             // Parse your provider-specific JSON format
//!             Some(SimpleMessage { /* ... */ })
//!         }).await
//!     }
//! }
//! ```
//!
//! # Example (JSON Array)
//!
//! ```ignore
//! use message_extractor::parsing_helpers::parse_json_array_file;
//!
//! #[async_trait]
//! impl MessageExtractor for MyExtractor {
//!     async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
//!         parse_json_array_file(session_path, "messages", |json| {
//!             // Parse your provider-specific JSON format
//!             Some(SimpleMessage { /* ... */ })
//!         }).await
//!     }
//! }
//! ```

use crate::error::Result;
use crate::types::SimpleMessage;
use serde_json::Value;
use std::path::Path;
use tokio::fs::{self, File};
use tokio::io::{AsyncBufReadExt, BufReader};

/// Parse a JSONL file (line-delimited JSON)
///
/// Each line is parsed as JSON and passed to the parser function.
/// Lines that don't parse as valid JSON are silently skipped.
/// The parser function should return `Some(message)` for valid messages
/// or `None` to skip that line.
///
/// # Arguments
///
/// * `path` - Path to the JSONL file
/// * `parser` - Function to convert JSON Value to `SimpleMessage`
///
/// # Returns
///
/// Vector of all successfully parsed messages
///
/// # Errors
///
/// Returns an error if the file cannot be opened or read.
///
/// # Example
///
/// ```ignore
/// let messages = parse_jsonl_file(path, |json| {
///     let role_str = json.get("role")?.as_str()?;
///     let content = json.get("content")?.as_str()?.to_string();
///     Some(SimpleMessage {
///         role: match role_str {
///             "user" => MessageRole::User,
///             "assistant" => MessageRole::Assistant,
///             _ => return None,
///         },
///         content,
///         timestamp: None,
///     })
/// }).await?;
/// ```
pub async fn parse_jsonl_file<F>(path: &Path, parser: F) -> Result<Vec<SimpleMessage>>
where
    F: Fn(&Value) -> Option<SimpleMessage>,
{
    let file = File::open(path).await?;
    let reader = BufReader::new(file);
    let mut lines = reader.lines();
    let mut messages = Vec::new();

    while let Some(line) = lines.next_line().await? {
        // Skip empty lines
        if line.trim().is_empty() {
            continue;
        }

        // Parse JSON and extract message
        if let Ok(value) = serde_json::from_str::<Value>(&line)
            && let Some(msg) = parser(&value)
        {
            messages.push(msg);
        }
        // Silently skip invalid JSON lines (could be incomplete writes)
    }

    Ok(messages)
}

/// Parse a JSON file containing an array of messages
///
/// Reads the entire file, parses it as JSON, extracts the array at the given key,
/// and parses each array element with the parser function.
///
/// # Arguments
///
/// * `path` - Path to the JSON file
/// * `array_key` - Key in the JSON object containing the message array (e.g., "messages", "conversation", "history")
/// * `parser` - Function to convert JSON Value to `SimpleMessage`
///
/// # Returns
///
/// Vector of all successfully parsed messages
///
/// # Errors
///
/// Returns an error if the file cannot be opened or read.
///
/// # Example
///
/// ```ignore
/// let messages = parse_json_array_file(path, "conversation", |json| {
///     let role_str = json.get("role")?.as_str()?;
///     let content = json.get("content")?.as_str()?.to_string();
///     Some(SimpleMessage {
///         role: match role_str {
///             "user" => MessageRole::User,
///             "assistant" => MessageRole::Assistant,
///             _ => return None,
///         },
///         content,
///         timestamp: None,
///     })
/// }).await?;
/// ```
pub async fn parse_json_array_file<F>(
    path: &Path,
    array_key: &str,
    parser: F,
) -> Result<Vec<SimpleMessage>>
where
    F: Fn(&Value) -> Option<SimpleMessage>,
{
    let content = fs::read_to_string(path).await?;
    let json: Value = serde_json::from_str(&content)?;

    let mut messages = Vec::new();

    if let Some(array) = json.get(array_key).and_then(Value::as_array) {
        for item in array {
            if let Some(msg) = parser(item) {
                messages.push(msg);
            }
        }
    }

    Ok(messages)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::MessageRole;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn test_parser(value: &Value) -> Option<SimpleMessage> {
        let role_str = value.get("role")?.as_str()?;
        let role = match role_str {
            "user" => MessageRole::User,
            "assistant" => MessageRole::Assistant,
            _ => return None,
        };
        let content = value.get("content")?.as_str()?.to_string();

        Some(SimpleMessage {
            role,
            content,
            timestamp: None,
        })
    }

    #[tokio::test]
    async fn test_parse_jsonl_file() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, r#"{{"role":"user","content":"Hello"}}"#).unwrap();
        writeln!(
            temp_file,
            r#"{{"role":"assistant","content":"Hi there"}}"#
        )
        .unwrap();

        let messages = parse_jsonl_file(temp_file.path(), test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].role, MessageRole::User);
        assert_eq!(messages[0].content, "Hello");
        assert_eq!(messages[1].role, MessageRole::Assistant);
        assert_eq!(messages[1].content, "Hi there");
    }

    #[tokio::test]
    async fn test_parse_jsonl_skips_empty_lines() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, r#"{{"role":"user","content":"Hello"}}"#).unwrap();
        writeln!(temp_file, "").unwrap(); // Empty line
        writeln!(temp_file, r#"{{"role":"assistant","content":"Hi"}}"#).unwrap();

        let messages = parse_jsonl_file(temp_file.path(), test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 2);
    }

    #[tokio::test]
    async fn test_parse_jsonl_skips_invalid_json() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, r#"{{"role":"user","content":"Hello"}}"#).unwrap();
        writeln!(temp_file, "not valid json").unwrap();
        writeln!(temp_file, r#"{{"role":"assistant","content":"Hi"}}"#).unwrap();

        let messages = parse_jsonl_file(temp_file.path(), test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 2);
    }

    #[tokio::test]
    async fn test_parse_json_array_file() {
        let mut temp_file = NamedTempFile::new().unwrap();
        write!(
            temp_file,
            r#"{{"messages":[{{"role":"user","content":"Hello"}},{{"role":"assistant","content":"Hi"}}]}}"#
        )
        .unwrap();

        let messages = parse_json_array_file(temp_file.path(), "messages", test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].role, MessageRole::User);
        assert_eq!(messages[0].content, "Hello");
        assert_eq!(messages[1].role, MessageRole::Assistant);
        assert_eq!(messages[1].content, "Hi");
    }

    #[tokio::test]
    async fn test_parse_json_array_handles_missing_key() {
        let mut temp_file = NamedTempFile::new().unwrap();
        write!(temp_file, r#"{{"other_key":[]}}"#).unwrap();

        let messages = parse_json_array_file(temp_file.path(), "messages", test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 0);
    }

    #[tokio::test]
    async fn test_parse_json_array_with_different_key() {
        let mut temp_file = NamedTempFile::new().unwrap();
        write!(
            temp_file,
            r#"{{"conversation":[{{"role":"user","content":"Test"}}]}}"#
        )
        .unwrap();

        let messages = parse_json_array_file(temp_file.path(), "conversation", test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].content, "Test");
    }
}
