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
use crate::types::{MessageRole, SimpleMessage};
use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::Value;
use std::path::Path;
use std::{fmt, fs as std_fs, io as std_io};
use tokio::fs::{self, File};
use tokio::io::{AsyncBufReadExt, BufReader};

const JSON_ARRAY_STREAM_THRESHOLD_BYTES: u64 = 2 * 1024 * 1024;

/// Parse a standard "user" / "assistant" / "system" role string.
///
/// Returns `None` for unrecognised role strings, causing the caller to skip
/// the message.  Used by most provider extractors that share this convention.
#[must_use]
pub fn parse_standard_role(role_str: &str) -> Option<MessageRole> {
    match role_str {
        "user" => Some(MessageRole::User),
        "assistant" => Some(MessageRole::Assistant),
        "system" => Some(MessageRole::System),
        _ => None,
    }
}

/// Parse an RFC-3339 timestamp string into a UTC `DateTime`.
///
/// Returns `None` if the string is absent or cannot be parsed.
#[must_use]
pub fn parse_rfc3339_timestamp(value: &Value, key: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    value
        .get(key)?
        .as_str()
        .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
        .map(|t| t.with_timezone(&chrono::Utc))
}

/// Parse a Unix-seconds timestamp integer into a UTC `DateTime`.
#[must_use]
pub fn parse_unix_secs_timestamp(
    value: &Value,
    key: &str,
) -> Option<chrono::DateTime<chrono::Utc>> {
    value
        .get(key)?
        .as_i64()
        .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
        .map(|t| t.with_timezone(&chrono::Utc))
}

/// Parse a Unix-milliseconds timestamp integer into a UTC `DateTime`.
#[must_use]
pub fn parse_unix_millis_timestamp(
    value: &Value,
    key: &str,
) -> Option<chrono::DateTime<chrono::Utc>> {
    value
        .get(key)?
        .as_i64()
        .and_then(chrono::DateTime::from_timestamp_millis)
        .map(|t| t.with_timezone(&chrono::Utc))
}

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

    let array = if array_key.is_empty() {
        json.as_array()
    } else {
        json.get(array_key).and_then(Value::as_array)
    };

    if let Some(array) = array {
        for item in array {
            if let Some(msg) = parser(item) {
                messages.push(msg);
            }
        }
    }

    Ok(messages)
}

/// Streams a top-level or keyed JSON array and converts matching elements to messages.
#[allow(
    clippy::items_after_statements,
    clippy::missing_errors_doc,
    clippy::too_many_lines
)]
pub async fn parse_json_array_streaming_file<F>(
    path: &Path,
    array_key: &str,
    parser: F,
) -> Result<Vec<SimpleMessage>>
where
    F: Fn(&Value) -> Option<SimpleMessage> + Send + Sync + 'static,
{
    let path = path.to_path_buf();
    let array_key = array_key.to_string();

    tokio::task::spawn_blocking(move || -> Result<Vec<SimpleMessage>> {
        let file = std_fs::File::open(path)?;
        let reader = std_io::BufReader::new(file);
        let mut messages = Vec::new();
        let mut deserializer = serde_json::Deserializer::from_reader(reader);

        struct SeqSeed<'a, F> {
            parser: &'a F,
            messages: &'a mut Vec<SimpleMessage>,
        }

        impl<'de, F> DeserializeSeed<'de> for SeqSeed<'_, F>
        where
            F: Fn(&Value) -> Option<SimpleMessage>,
        {
            type Value = ();

            fn deserialize<D>(self, deserializer: D) -> std::result::Result<(), D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                deserializer.deserialize_seq(SeqVisitor {
                    parser: self.parser,
                    messages: self.messages,
                })
            }
        }

        struct SeqVisitor<'a, F> {
            parser: &'a F,
            messages: &'a mut Vec<SimpleMessage>,
        }

        impl<'de, F> Visitor<'de> for SeqVisitor<'_, F>
        where
            F: Fn(&Value) -> Option<SimpleMessage>,
        {
            type Value = ();

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a sequence")
            }

            fn visit_seq<A>(self, mut seq: A) -> std::result::Result<(), A::Error>
            where
                A: SeqAccess<'de>,
            {
                while let Some(value) = seq.next_element::<Value>()? {
                    if let Some(msg) = (self.parser)(&value) {
                        self.messages.push(msg);
                    }
                }
                Ok(())
            }
        }

        struct RootVisitor<'a, F> {
            array_key: &'a str,
            parser: &'a F,
            messages: &'a mut Vec<SimpleMessage>,
        }

        impl<'de, F> Visitor<'de> for RootVisitor<'_, F>
        where
            F: Fn(&Value) -> Option<SimpleMessage>,
        {
            type Value = ();

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON object or array")
            }

            fn visit_seq<A>(self, mut seq: A) -> std::result::Result<(), A::Error>
            where
                A: SeqAccess<'de>,
            {
                if self.array_key.is_empty() {
                    while let Some(value) = seq.next_element::<Value>()? {
                        if let Some(msg) = (self.parser)(&value) {
                            self.messages.push(msg);
                        }
                    }
                    return Ok(());
                }

                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(())
            }

            fn visit_map<A>(self, mut map: A) -> std::result::Result<(), A::Error>
            where
                A: MapAccess<'de>,
            {
                while let Some(key) = map.next_key::<String>()? {
                    if key == self.array_key {
                        map.next_value_seed(SeqSeed {
                            parser: self.parser,
                            messages: self.messages,
                        })?;
                    } else {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
                Ok(())
            }
        }

        Deserializer::deserialize_any(
            &mut deserializer,
            RootVisitor {
                array_key: array_key.as_str(),
                parser: &parser,
                messages: &mut messages,
            },
        )?;

        Ok(messages)
    })
    .await
    .map_err(std::io::Error::other)?
}

/// Parses a JSON array with buffered or streaming I/O based on file size.
#[allow(clippy::missing_errors_doc)]
pub async fn parse_json_array_auto_file<F>(
    path: &Path,
    array_key: &str,
    parser: F,
) -> Result<Vec<SimpleMessage>>
where
    F: Fn(&Value) -> Option<SimpleMessage> + Send + Sync + 'static,
{
    let size = fs::metadata(path).await?.len();
    if size >= JSON_ARRAY_STREAM_THRESHOLD_BYTES {
        parse_json_array_streaming_file(path, array_key, parser).await
    } else {
        parse_json_array_file(path, array_key, parser).await
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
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

    fn build_messages_json(count: usize, content: &str) -> String {
        let mut buffer = String::from("{\"messages\":[");
        for idx in 0..count {
            if idx > 0 {
                buffer.push(',');
            }
            buffer.push_str("{\"role\":\"user\",\"content\":\"");
            buffer.push_str(content);
            buffer.push(' ');
            buffer.push_str(&idx.to_string());
            buffer.push_str("\"}");
        }
        buffer.push_str("]}");
        buffer
    }

    #[tokio::test]
    async fn test_parse_jsonl_file() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, r#"{{"role":"user","content":"Hello"}}"#).unwrap();
        writeln!(temp_file, r#"{{"role":"assistant","content":"Hi there"}}"#).unwrap();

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
        writeln!(temp_file).unwrap();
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

    #[tokio::test]
    async fn test_parse_json_array_with_top_level_array() {
        let mut temp_file = NamedTempFile::new().unwrap();
        write!(
            temp_file,
            r#"[{{"role":"user","content":"Hello"}},{{"role":"assistant","content":"Hi"}}]"#
        )
        .unwrap();

        let messages = parse_json_array_file(temp_file.path(), "", test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].content, "Hello");
        assert_eq!(messages[1].content, "Hi");
    }

    #[tokio::test]
    async fn test_parse_json_array_streaming_with_key() {
        let mut temp_file = NamedTempFile::new().unwrap();
        write!(
            temp_file,
            r#"{{"messages":[{{"role":"user","content":"Hello"}},{{"role":"assistant","content":"Hi"}}]}}"#
        )
        .unwrap();

        let messages = parse_json_array_streaming_file(temp_file.path(), "messages", test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].content, "Hello");
        assert_eq!(messages[1].content, "Hi");
    }

    #[tokio::test]
    async fn test_parse_json_array_streaming_with_top_level_array() {
        let mut temp_file = NamedTempFile::new().unwrap();
        write!(
            temp_file,
            r#"[{{"role":"user","content":"Hello"}},{{"role":"assistant","content":"Hi"}}]"#
        )
        .unwrap();

        let messages = parse_json_array_streaming_file(temp_file.path(), "", test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].content, "Hello");
        assert_eq!(messages[1].content, "Hi");
    }

    #[tokio::test]
    async fn test_parse_json_array_auto_with_key() {
        let mut temp_file = NamedTempFile::new().unwrap();
        write!(
            temp_file,
            r#"{{"messages":[{{"role":"user","content":"Hello"}},{{"role":"assistant","content":"Hi"}}]}}"#
        )
        .unwrap();

        let messages = parse_json_array_auto_file(temp_file.path(), "messages", test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].content, "Hello");
        assert_eq!(messages[1].content, "Hi");
    }

    #[tokio::test]
    async fn test_parse_json_array_auto_with_top_level_array() {
        let mut temp_file = NamedTempFile::new().unwrap();
        write!(
            temp_file,
            r#"[{{"role":"user","content":"Hello"}},{{"role":"assistant","content":"Hi"}}]"#
        )
        .unwrap();

        let messages = parse_json_array_auto_file(temp_file.path(), "", test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].content, "Hello");
        assert_eq!(messages[1].content, "Hi");
    }

    #[tokio::test]
    async fn test_parse_json_array_auto_large_file() {
        let content = "a".repeat(100);
        let payload = build_messages_json(20_000, &content);
        let mut temp_file = NamedTempFile::new().unwrap();
        write!(temp_file, "{payload}").unwrap();

        let file_size = std::fs::metadata(temp_file.path()).unwrap().len();
        assert!(file_size >= super::JSON_ARRAY_STREAM_THRESHOLD_BYTES);

        let messages = parse_json_array_auto_file(temp_file.path(), "messages", test_parser)
            .await
            .unwrap();

        assert_eq!(messages.len(), 20_000);
    }
}
