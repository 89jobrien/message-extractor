# Example Test Implementations

Copy-paste examples for quickly improving test coverage.

## Provider Unit Tests

Add these to the bottom of each provider file (e.g., `src/providers/claude.rs`):

### Claude Provider

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_user_message_with_string_content() {
        let json = json!({
            "type": "user",
            "message": {"content": "Hello, world!"},
            "timestamp": "2024-01-15T10:00:00Z"
        });
        
        let msg = parse_claude_message(&json).unwrap();
        assert_eq!(msg.role, MessageRole::User);
        assert_eq!(msg.content, "Hello, world!");
        assert!(msg.timestamp.is_some());
    }

    #[test]
    fn parse_assistant_message_with_content_blocks() {
        let json = json!({
            "type": "assistant",
            "message": {
                "content": [
                    {"text": "First paragraph."},
                    {"text": "Second paragraph."}
                ]
            },
            "timestamp": "2024-01-15T10:00:05Z"
        });
        
        let msg = parse_claude_message(&json).unwrap();
        assert_eq!(msg.role, MessageRole::Assistant);
        assert_eq!(msg.content, "First paragraph.\nSecond paragraph.");
    }

    #[test]
    fn parse_message_without_timestamp() {
        let json = json!({
            "type": "user",
            "message": {"content": "No timestamp"}
        });
        
        let msg = parse_claude_message(&json).unwrap();
        assert!(msg.timestamp.is_none());
    }

    #[test]
    fn returns_none_for_system_message() {
        let json = json!({
            "type": "system",
            "message": {"content": "System message"}
        });
        
        assert!(parse_claude_message(&json).is_none());
    }

    #[test]
    fn returns_none_for_unknown_type() {
        let json = json!({
            "type": "unknown",
            "message": {"content": "Unknown type"}
        });
        
        assert!(parse_claude_message(&json).is_none());
    }

    #[test]
    fn returns_none_for_missing_message_field() {
        let json = json!({
            "type": "user",
            "timestamp": "2024-01-15T10:00:00Z"
        });
        
        assert!(parse_claude_message(&json).is_none());
    }

    #[test]
    fn returns_none_for_missing_content_field() {
        let json = json!({
            "type": "user",
            "message": {}
        });
        
        assert!(parse_claude_message(&json).is_none());
    }

    #[test]
    fn handles_invalid_timestamp_format() {
        let json = json!({
            "type": "user",
            "message": {"content": "Hello"},
            "timestamp": "not-a-valid-timestamp"
        });
        
        let msg = parse_claude_message(&json).unwrap();
        assert!(msg.timestamp.is_none());
    }
}
```

### Gemini Provider

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_user_message() {
        let json = json!({
            "role": "user",
            "parts": [{"text": "What is Rust?"}]
        });
        
        let msg = parse_gemini_message(&json).unwrap();
        assert_eq!(msg.role, MessageRole::User);
        assert_eq!(msg.content, "What is Rust?");
    }

    #[test]
    fn parse_model_message_as_assistant() {
        let json = json!({
            "role": "model",
            "parts": [{"text": "Rust is a systems programming language."}]
        });
        
        let msg = parse_gemini_message(&json).unwrap();
        assert_eq!(msg.role, MessageRole::Assistant);
    }

    #[test]
    fn parse_multiple_parts() {
        let json = json!({
            "role": "user",
            "parts": [
                {"text": "Part one."},
                {"text": "Part two."}
            ]
        });
        
        let msg = parse_gemini_message(&json).unwrap();
        assert_eq!(msg.content, "Part one.\nPart two.");
    }

    #[test]
    fn returns_none_for_unknown_role() {
        let json = json!({
            "role": "unknown",
            "parts": [{"text": "Test"}]
        });
        
        assert!(parse_gemini_message(&json).is_none());
    }

    #[test]
    fn returns_none_for_missing_parts() {
        let json = json!({
            "role": "user"
        });
        
        assert!(parse_gemini_message(&json).is_none());
    }

    #[test]
    fn handles_empty_parts_array() {
        let json = json!({
            "role": "user",
            "parts": []
        });
        
        let msg = parse_gemini_message(&json).unwrap();
        assert_eq!(msg.content, "");
    }
}
```

### Cursor Provider

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_user_message() {
        let json = json!({
            "role": "user",
            "message": "Explain const",
            "timestamp": 1705315200000_i64
        });
        
        let msg = parse_cursor_message(&json).unwrap();
        assert_eq!(msg.role, MessageRole::User);
        assert_eq!(msg.content, "Explain const");
        assert!(msg.timestamp.is_some());
    }

    #[test]
    fn parse_assistant_message() {
        let json = json!({
            "role": "assistant",
            "message": "const is immutable",
            "timestamp": 1705315205000_i64
        });
        
        let msg = parse_cursor_message(&json).unwrap();
        assert_eq!(msg.role, MessageRole::Assistant);
    }

    #[test]
    fn parse_system_message() {
        let json = json!({
            "role": "system",
            "message": "System message"
        });
        
        let msg = parse_cursor_message(&json).unwrap();
        assert_eq!(msg.role, MessageRole::System);
    }

    #[test]
    fn handles_missing_timestamp() {
        let json = json!({
            "role": "user",
            "message": "Test"
        });
        
        let msg = parse_cursor_message(&json).unwrap();
        assert!(msg.timestamp.is_none());
    }

    #[test]
    fn returns_none_for_invalid_timestamp() {
        let json = json!({
            "role": "user",
            "message": "Test",
            "timestamp": "not-a-number"
        });
        
        let msg = parse_cursor_message(&json).unwrap();
        assert!(msg.timestamp.is_none());
    }
}
```

---

## Integration Tests

Add to `tests/integration_tests.rs`:

```rust
#[tokio::test]
async fn test_gemini_extractor() {
    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Gemini).unwrap();

    let messages = extractor
        .extract_messages(Path::new("tests/fixtures/gemini_session.json"))
        .await
        .unwrap();

    assert_eq!(messages.len(), 4, "Fixture should have 4 messages");
    assert!(
        messages.iter().any(|m| matches!(m.role, MessageRole::User)),
        "Should have user messages"
    );
    assert!(
        messages.iter().any(|m| matches!(m.role, MessageRole::Assistant)),
        "Should have assistant messages"
    );
}

#[tokio::test]
async fn test_droid_extractor() {
    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Droid).unwrap();

    let messages = extractor
        .extract_messages(Path::new("tests/fixtures/droid_session.json"))
        .await
        .unwrap();

    assert!(!messages.is_empty(), "Should extract messages");
}

#[tokio::test]
async fn test_opencode_extractor() {
    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::OpenCode).unwrap();

    let messages = extractor
        .extract_messages(Path::new("tests/fixtures/opencode_session.jsonl"))
        .await
        .unwrap();

    assert!(!messages.is_empty(), "Should extract messages");
}

#[tokio::test]
async fn test_cursor_extractor() {
    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Cursor).unwrap();

    let messages = extractor
        .extract_messages(Path::new("tests/fixtures/cursor_session.json"))
        .await
        .unwrap();

    assert!(!messages.is_empty(), "Should extract messages");
}
```

---

## Error Handling Tests

Create `tests/error_handling_tests.rs`:

```rust
#![allow(clippy::unwrap_used, clippy::expect_used)]

use message_extractor::*;
use std::io::Write;
use std::path::Path;
use tempfile::NamedTempFile;

#[tokio::test]
async fn extractor_returns_error_for_nonexistent_file() {
    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Claude).unwrap();

    let result = extractor
        .extract_messages(Path::new("/nonexistent/file.jsonl"))
        .await;

    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), ExtractorError::IoError(_)));
}

#[tokio::test]
async fn claude_extractor_skips_malformed_jsonl_lines() {
    let mut temp = NamedTempFile::new().unwrap();
    writeln!(temp, r#"{{"type":"user","message":{{"content":"valid message"}}}}"#).unwrap();
    writeln!(temp, "this is not valid json").unwrap();
    writeln!(temp, r#"{{"type":"assistant","message":{{"content":"another valid message"}}}}"#).unwrap();

    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Claude).unwrap();

    let messages = extractor.extract_messages(temp.path()).await.unwrap();

    // Should skip the invalid line and return 2 valid messages
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].content, "valid message");
    assert_eq!(messages[1].content, "another valid message");
}

#[tokio::test]
async fn extractor_handles_empty_file() {
    let temp = NamedTempFile::new().unwrap();

    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Claude).unwrap();

    let messages = extractor.extract_messages(temp.path()).await.unwrap();

    assert!(messages.is_empty());
}

#[tokio::test]
async fn extractor_handles_file_with_only_whitespace() {
    let mut temp = NamedTempFile::new().unwrap();
    writeln!(temp, "").unwrap();
    writeln!(temp, "   ").unwrap();
    writeln!(temp, "\t\t").unwrap();

    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Claude).unwrap();

    let messages = extractor.extract_messages(temp.path()).await.unwrap();

    assert!(messages.is_empty());
}

#[tokio::test]
async fn json_array_extractor_handles_missing_key() {
    let mut temp = NamedTempFile::new().unwrap();
    write!(temp, r#"{{"wrong_key":[]}}"#).unwrap();

    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Copilot).unwrap();

    let messages = extractor.extract_messages(temp.path()).await.unwrap();

    assert!(messages.is_empty());
}

#[tokio::test]
async fn json_array_extractor_handles_invalid_json() {
    let mut temp = NamedTempFile::new().unwrap();
    write!(temp, r#"not valid json at all"#).unwrap();

    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Copilot).unwrap();

    let result = extractor.extract_messages(temp.path()).await;

    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), ExtractorError::JsonError(_)));
}

#[tokio::test]
async fn extractor_handles_unicode_content() {
    let mut temp = NamedTempFile::new().unwrap();
    writeln!(
        temp,
        r#"{{"type":"user","message":{{"content":"Hello 👋 مرحبا שלום こんにちは"}}}}"#
    )
    .unwrap();

    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Claude).unwrap();

    let messages = extractor.extract_messages(temp.path()).await.unwrap();

    assert_eq!(messages.len(), 1);
    assert!(messages[0].content.contains("👋"));
    assert!(messages[0].content.contains("مرحبا"));
}

#[tokio::test]
async fn extractor_handles_very_long_message() {
    let long_content = "x".repeat(100_000); // 100KB message
    let mut temp = NamedTempFile::new().unwrap();
    writeln!(
        temp,
        r#"{{"type":"user","message":{{"content":"{}"}}}}"#,
        long_content
    )
    .unwrap();

    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Claude).unwrap();

    let messages = extractor.extract_messages(temp.path()).await.unwrap();

    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].content.len(), 100_000);
}
```

---

## File Watching Integration Tests

Create `message-watcher/tests/watcher_integration_tests.rs`:

```rust
use message_extractor::{ExtractorRegistry, Provider};
use message_watcher::{MessageEvent, WatcherConfig, WatcherState};
use std::fs::{File, OpenOptions};
use std::io::Write;
use tempfile::TempDir;
use tokio::time::{timeout, Duration};

#[tokio::test]
async fn watcher_detects_new_file_creation() {
    let temp_dir = TempDir::new().unwrap();
    let mut config = WatcherConfig::default();
    // NOTE: This assumes WatcherConfig has a method to set provider paths
    // Adjust based on actual API

    let (state, mut rx) = WatcherState::new(&config);
    let _running = state
        .with_registry(ExtractorRegistry::new())
        .initialize()
        .await
        .run()
        .unwrap();

    // Give watcher time to start
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Create new session file
    let session_file = temp_dir.path().join("new_session.jsonl");
    let mut file = File::create(&session_file).unwrap();
    writeln!(
        file,
        r#"{{"type":"user","message":{{"content":"test message"}}}}"#
    )
    .unwrap();
    file.sync_all().unwrap();

    // Should receive event
    let event = timeout(Duration::from_secs(1), rx.recv())
        .await
        .expect("timeout waiting for event")
        .expect("channel closed");

    assert_eq!(event.message.content, "test message");
}

#[tokio::test]
async fn watcher_detects_file_modification() {
    let temp_dir = TempDir::new().unwrap();
    let session_file = temp_dir.path().join("session.jsonl");

    // Create initial file
    let mut file = File::create(&session_file).unwrap();
    writeln!(
        file,
        r#"{{"type":"user","message":{{"content":"initial"}}}}"#
    )
    .unwrap();
    file.sync_all().unwrap();
    drop(file);

    let mut config = WatcherConfig::default();
    // Configure with temp_dir

    let (state, mut rx) = WatcherState::new(&config);
    let _running = state
        .with_registry(ExtractorRegistry::new())
        .initialize()
        .await
        .run()
        .unwrap();

    // Drain initial events
    tokio::time::sleep(Duration::from_millis(100)).await;
    while rx.try_recv().is_ok() {}

    // Append new message
    let mut file = OpenOptions::new()
        .append(true)
        .open(&session_file)
        .unwrap();
    writeln!(
        file,
        r#"{{"type":"assistant","message":{{"content":"appended"}}}}"#
    )
    .unwrap();
    file.sync_all().unwrap();

    // Should receive new message
    let event = timeout(Duration::from_secs(1), rx.recv())
        .await
        .expect("timeout")
        .expect("channel closed");

    assert_eq!(event.message.content, "appended");
}

#[tokio::test]
async fn watcher_handles_rapid_updates() {
    let temp_dir = TempDir::new().unwrap();
    let session_file = temp_dir.path().join("session.jsonl");
    File::create(&session_file).unwrap();

    let mut config = WatcherConfig::default();
    // Configure with temp_dir

    let (state, mut rx) = WatcherState::new(&config);
    let _running = state
        .with_registry(ExtractorRegistry::new())
        .initialize()
        .await
        .run()
        .unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;
    while rx.try_recv().is_ok() {}

    // Rapidly append 10 messages
    let mut file = OpenOptions::new()
        .append(true)
        .open(&session_file)
        .unwrap();
    for i in 0..10 {
        writeln!(
            file,
            r#"{{"type":"user","message":{{"content":"message {}"}}}}"#,
            i
        )
        .unwrap();
    }
    file.sync_all().unwrap();

    // Should receive all 10 messages
    let mut received = Vec::new();
    while received.len() < 10 {
        match timeout(Duration::from_secs(1), rx.recv()).await {
            Ok(Ok(event)) => received.push(event),
            _ => break,
        }
    }

    assert_eq!(received.len(), 10);
}
```

---

## Test Utilities

Create `tests/common/mod.rs`:

```rust
#![allow(dead_code)]

use message_extractor::{MessageRole, SimpleMessage};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use tempfile::{NamedTempFile, TempDir};

/// Create a temporary JSONL file with the given lines
pub fn create_temp_jsonl(lines: &[&str]) -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("test.jsonl");
    let mut file = File::create(&path).unwrap();
    for line in lines {
        writeln!(file, "{}", line).unwrap();
    }
    (dir, path)
}

/// Create a temporary JSON file with the given content
pub fn create_temp_json(content: &str) -> NamedTempFile {
    let mut file = NamedTempFile::new().unwrap();
    write!(file, "{}", content).unwrap();
    file
}

/// Assert that a message has the expected properties
pub fn assert_message(msg: &SimpleMessage, role: MessageRole, content_contains: &str) {
    assert_eq!(msg.role, role);
    assert!(
        msg.content.contains(content_contains),
        "Expected '{}' in content, got '{}'",
        content_contains,
        msg.content
    );
}

/// Assert that a message has specific content
pub fn assert_message_content(msg: &SimpleMessage, role: MessageRole, content: &str) {
    assert_eq!(msg.role, role);
    assert_eq!(msg.content, content);
}

pub mod fixtures {
    /// Valid Claude user message
    pub fn valid_claude_user() -> &'static str {
        r#"{"type":"user","message":{"content":"Hello"},"timestamp":"2024-01-15T10:00:00Z"}"#
    }

    /// Valid Claude assistant message
    pub fn valid_claude_assistant() -> &'static str {
        r#"{"type":"assistant","message":{"content":"Hi there"},"timestamp":"2024-01-15T10:00:05Z"}"#
    }

    /// Malformed JSON line
    pub fn malformed_json() -> &'static str {
        r#"{"invalid": json without quotes}"#
    }

    /// Claude message with content blocks
    pub fn claude_content_blocks() -> &'static str {
        r#"{"type":"user","message":{"content":[{"text":"Block 1"},{"text":"Block 2"}]}}"#
    }

    /// Empty JSONL file content
    pub fn empty_jsonl() -> &'static str {
        ""
    }

    /// JSONL with only whitespace
    pub fn whitespace_only() -> &'static str {
        "\n  \n\t\n"
    }
}

/// Builder for creating test messages
pub struct MessageBuilder {
    role: MessageRole,
    content: String,
    timestamp: Option<chrono::DateTime<chrono::Utc>>,
}

impl MessageBuilder {
    pub fn user() -> Self {
        Self {
            role: MessageRole::User,
            content: String::new(),
            timestamp: None,
        }
    }

    pub fn assistant() -> Self {
        Self {
            role: MessageRole::Assistant,
            content: String::new(),
            timestamp: None,
        }
    }

    pub fn with_content(mut self, content: impl Into<String>) -> Self {
        self.content = content.into();
        self
    }

    pub fn with_timestamp(mut self, timestamp: chrono::DateTime<chrono::Utc>) -> Self {
        self.timestamp = Some(timestamp);
        self
    }

    pub fn build(self) -> SimpleMessage {
        SimpleMessage {
            role: self.role,
            content: self.content,
            timestamp: self.timestamp,
        }
    }
}
```

Usage example:
```rust
mod common;

#[tokio::test]
async fn test_with_utilities() {
    use common::*;

    let (dir, path) = create_temp_jsonl(&[
        fixtures::valid_claude_user(),
        fixtures::malformed_json(),
        fixtures::valid_claude_assistant(),
    ]);

    let messages = extractor.extract_messages(&path).await.unwrap();

    assert_eq!(messages.len(), 2); // Skips malformed line
    assert_message(&messages[0], MessageRole::User, "Hello");
    assert_message(&messages[1], MessageRole::Assistant, "Hi there");
}

#[test]
fn test_message_builder() {
    use common::MessageBuilder;

    let msg = MessageBuilder::user()
        .with_content("Test message")
        .build();

    assert_eq!(msg.role, MessageRole::User);
    assert_eq!(msg.content, "Test message");
}
```

---

## Quick Copy-Paste Checklist

1. **Provider unit tests**: Copy appropriate provider test module to provider file
2. **Integration tests**: Copy missing provider tests to `tests/integration_tests.rs`
3. **Error tests**: Copy `tests/error_handling_tests.rs` in full
4. **Test utilities**: Copy `tests/common/mod.rs` in full
5. **File watching**: Copy `message-watcher/tests/watcher_integration_tests.rs` and adapt

Remember to:
- Update `#[allow(clippy::unwrap_used)]` at test file top
- Import necessary types
- Adjust paths if needed
- Run `cargo test` to verify
