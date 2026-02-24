# Test Suite Improvement Recommendations

**Quick Reference for Developers**

## Overview

Current test suite: **67 tests, ~55-60% coverage, 6/10 health score**

Main issues:
- Missing unit tests for provider parsers (7 providers, 0 unit tests)
- No tests for file watching logic (369 lines untested)
- Minimal error handling coverage
- No E2E tests

---

## Quick Wins (< 1 hour each)

### 1. Add Missing Provider Integration Tests

```bash
# Currently MISSING tests for: Gemini, Droid, OpenCode, Cursor
# Add to tests/integration_tests.rs:

#[tokio::test]
async fn test_gemini_extractor() {
    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Gemini).unwrap();
    let messages = extractor
        .extract_messages(Path::new("tests/fixtures/gemini_session.json"))
        .await
        .unwrap();
    
    assert!(!messages.is_empty());
    assert!(messages.iter().any(|m| matches!(m.role, MessageRole::User)));
}

// Repeat for Droid, OpenCode, Cursor
```

### 2. Improve Weak Assertions

```bash
# BEFORE (weak):
assert!(!messages.is_empty());

# AFTER (strong):
assert_eq!(messages.len(), 4, "Expected 4 messages from fixture");
assert_eq!(messages[0].role, MessageRole::User);
assert_eq!(messages[0].content, "Hello, can you help me with Rust?");
assert!(messages[0].timestamp.is_some());
```

### 3. Fix Commented Performance Test

In `message-watcher/tests/incremental_reading_tests.rs:154`:

```rust
// OPTION 1: Move to benchmarks
// Remove from tests, add to benches/incremental_bench.rs

// OPTION 2: Use statistical bounds
let speedup = full_duration.as_micros() / incremental_duration.as_micros();
assert!(speedup >= 5, "Expected 5x+ speedup, got {}x", speedup);
```

---

## Priority 1: Provider Unit Tests (1-2 days)

Each provider needs 5-8 unit tests. Example for Claude:

```rust
// src/providers/claude.rs

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_claude_message_user() {
        let json = json!({
            "type": "user",
            "message": {"content": "Hello"},
            "timestamp": "2024-01-15T10:00:00Z"
        });
        
        let msg = parse_claude_message(&json).unwrap();
        assert_eq!(msg.role, MessageRole::User);
        assert_eq!(msg.content, "Hello");
        assert!(msg.timestamp.is_some());
    }

    #[test]
    fn parse_claude_message_with_content_blocks() {
        let json = json!({
            "type": "assistant",
            "message": {
                "content": [
                    {"text": "First block"},
                    {"text": "Second block"}
                ]
            },
            "timestamp": "2024-01-15T10:00:00Z"
        });
        
        let msg = parse_claude_message(&json).unwrap();
        assert_eq!(msg.content, "First block\nSecond block");
    }

    #[test]
    fn parse_claude_message_missing_timestamp() {
        let json = json!({
            "type": "user",
            "message": {"content": "Hello"}
        });
        
        let msg = parse_claude_message(&json).unwrap();
        assert!(msg.timestamp.is_none());
    }

    #[test]
    fn parse_claude_message_invalid_type_returns_none() {
        let json = json!({
            "type": "unknown",
            "message": {"content": "Hello"}
        });
        
        assert!(parse_claude_message(&json).is_none());
    }

    #[test]
    fn parse_claude_message_missing_content_returns_none() {
        let json = json!({
            "type": "user",
            "message": {}
        });
        
        assert!(parse_claude_message(&json).is_none());
    }
}
```

Repeat for all 7 providers. Target: 35-56 new tests.

---

## Priority 2: Error Handling Tests (1 day)

### File I/O Error Tests

```rust
// tests/error_handling_tests.rs

#[tokio::test]
async fn extractor_handles_file_not_found() {
    let extractor = ClaudeExtractor;
    let result = extractor
        .extract_messages(Path::new("/nonexistent/file.jsonl"))
        .await;
    
    assert!(matches!(result, Err(ExtractorError::IoError(_))));
}

#[tokio::test]
async fn extractor_handles_permission_denied() {
    let temp = NamedTempFile::new().unwrap();
    let path = temp.path();
    
    // Make file unreadable (Unix only)
    #[cfg(unix)]
    {
        use std::fs::Permissions;
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, Permissions::from_mode(0o000)).unwrap();
        
        let extractor = ClaudeExtractor;
        let result = extractor.extract_messages(path).await;
        
        assert!(matches!(result, Err(ExtractorError::IoError(_))));
    }
}
```

### JSON Parsing Error Tests

```rust
#[tokio::test]
async fn extractor_skips_malformed_jsonl_lines() {
    let mut temp = NamedTempFile::new().unwrap();
    writeln!(temp, r#"{{"type":"user","message":{{"content":"valid"}}}}"#).unwrap();
    writeln!(temp, "not valid json at all").unwrap();
    writeln!(temp, r#"{{"type":"assistant","message":{{"content":"also valid"}}}}"#).unwrap();
    
    let extractor = ClaudeExtractor;
    let messages = extractor.extract_messages(temp.path()).await.unwrap();
    
    // Should skip invalid line and return 2 valid messages
    assert_eq!(messages.len(), 2);
}

#[tokio::test]
async fn extractor_handles_empty_file() {
    let temp = NamedTempFile::new().unwrap();
    
    let extractor = ClaudeExtractor;
    let messages = extractor.extract_messages(temp.path()).await.unwrap();
    
    assert!(messages.is_empty());
}
```

Target: 15-20 error scenario tests.

---

## Priority 3: File Watching Tests (2-3 days)

### Test File Creation Detection

```rust
// message-watcher/tests/watcher_integration_tests.rs

use tokio::time::{timeout, Duration};

#[tokio::test]
async fn watcher_detects_new_file_creation() {
    let temp_dir = TempDir::new().unwrap();
    let mut config = WatcherConfig::default();
    config = config.with_provider_path(Provider::Claude, temp_dir.path().to_path_buf());
    
    let (state, mut rx) = WatcherState::new(&config);
    let _running = state
        .with_registry(ExtractorRegistry::new())
        .initialize().await
        .run().unwrap();
    
    // Create new session file after watcher starts
    tokio::time::sleep(Duration::from_millis(100)).await;
    
    let session_file = temp_dir.path().join("new_session.jsonl");
    let mut file = File::create(&session_file).unwrap();
    writeln!(file, r#"{{"type":"user","message":{{"content":"test message"}}}}"#).unwrap();
    file.sync_all().unwrap();
    
    // Should receive event within 1 second
    let event = timeout(Duration::from_secs(1), rx.recv())
        .await
        .expect("timeout waiting for event")
        .expect("channel closed");
    
    assert_eq!(event.provider, Provider::Claude);
    assert_eq!(event.message.content, "test message");
}
```

### Test File Modification Detection

```rust
#[tokio::test]
async fn watcher_detects_file_append() {
    let temp_dir = TempDir::new().unwrap();
    let session_file = temp_dir.path().join("session.jsonl");
    
    // Create initial file
    let mut file = File::create(&session_file).unwrap();
    writeln!(file, r#"{{"type":"user","message":{{"content":"initial"}}}}"#).unwrap();
    file.sync_all().unwrap();
    drop(file);
    
    let mut config = WatcherConfig::default();
    config = config.with_provider_path(Provider::Claude, temp_dir.path().to_path_buf());
    
    let (state, mut rx) = WatcherState::new(&config);
    let _running = state
        .with_registry(ExtractorRegistry::new())
        .initialize().await
        .run().unwrap();
    
    // Drain initial events
    tokio::time::sleep(Duration::from_millis(100)).await;
    while rx.try_recv().is_ok() {}
    
    // Append new message
    let mut file = OpenOptions::new().append(true).open(&session_file).unwrap();
    writeln!(file, r#"{{"type":"assistant","message":{{"content":"appended"}}}}"#).unwrap();
    file.sync_all().unwrap();
    
    // Should receive only the new message
    let event = timeout(Duration::from_secs(1), rx.recv())
        .await
        .expect("timeout")
        .expect("channel closed");
    
    assert_eq!(event.message.content, "appended");
}
```

Target: 10-15 file watching tests.

---

## Priority 4: Expand Fixture Suite (1 day)

### Create Fixture Categories

```bash
tests/fixtures/
├── valid/              # Move existing fixtures here
│   ├── claude_session.jsonl
│   ├── codex_session.jsonl
│   └── ...
├── invalid/            # NEW: Malformed data
│   ├── claude_missing_type.jsonl
│   ├── claude_invalid_json.jsonl
│   ├── claude_wrong_content_type.json
│   └── ...
├── edge-cases/         # NEW: Edge cases
│   ├── claude_empty.jsonl
│   ├── claude_unicode.jsonl
│   ├── claude_large_message.jsonl
│   └── ...
└── regression/         # NEW: Known bugs
    └── issue_123_timestamp_parsing.jsonl
```

### Example Invalid Fixtures

```jsonl
# tests/fixtures/invalid/claude_missing_type.jsonl
{"message":{"content":"Missing type field"},"timestamp":"2024-01-15T10:00:00Z"}

# tests/fixtures/invalid/claude_invalid_json.jsonl
{"type":"user","message":{"content":"valid"}}
this is not valid json at all
{"type":"assistant","message":{"content":"also valid"}}

# tests/fixtures/invalid/claude_wrong_content_type.jsonl
{"type":"user","message":{"content":123},"timestamp":"2024-01-15T10:00:00Z"}
```

### Example Edge Case Fixtures

```jsonl
# tests/fixtures/edge-cases/claude_unicode.jsonl
{"type":"user","message":{"content":"Hello 👋 مرحبا שלום こんにちは"},"timestamp":"2024-01-15T10:00:00Z"}
{"type":"assistant","message":{"content":"Testing emoji: 🚀🔥💯"},"timestamp":"2024-01-15T10:00:05Z"}

# tests/fixtures/edge-cases/claude_empty.jsonl
(empty file)

# tests/fixtures/edge-cases/claude_large_message.jsonl
{"type":"user","message":{"content":"<10KB of text here>"},"timestamp":"2024-01-15T10:00:00Z"}
```

---

## Test Utilities Module

Create `tests/common/mod.rs`:

```rust
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use tempfile::TempDir;
use message_extractor::{MessageRole, SimpleMessage};

pub fn create_temp_jsonl(lines: &[&str]) -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("test.jsonl");
    let mut file = File::create(&path).unwrap();
    for line in lines {
        writeln!(file, "{}", line).unwrap();
    }
    (dir, path)
}

pub fn assert_message(msg: &SimpleMessage, role: MessageRole, content_contains: &str) {
    assert_eq!(msg.role, role);
    assert!(
        msg.content.contains(content_contains),
        "Expected '{}' in content, got '{}'",
        content_contains,
        msg.content
    );
}

pub mod fixtures {
    pub fn valid_claude_user() -> &'static str {
        r#"{"type":"user","message":{"content":"Hello"},"timestamp":"2024-01-15T10:00:00Z"}"#
    }
    
    pub fn malformed_json() -> &'static str {
        r#"{"invalid": json without quotes}"#
    }
}
```

Usage:
```rust
use common::*;

#[tokio::test]
async fn test_with_utilities() {
    let (dir, path) = create_temp_jsonl(&[
        fixtures::valid_claude_user(),
        fixtures::malformed_json(),
    ]);
    
    let messages = extractor.extract_messages(&path).await.unwrap();
    assert_message(&messages[0], MessageRole::User, "Hello");
}
```

---

## CI Configuration

Add to `.github/workflows/test.yml`:

```yaml
name: Test Suite

on:
  push:
    branches: [main, develop]
  pull_request:

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable

      - name: Run unit tests
        run: cargo test --lib --all-features

      - name: Run integration tests
        run: cargo test --tests --all-features

      - name: Run doc tests
        run: cargo test --doc --all-features

      - name: Run all tests with coverage
        run: |
          cargo install cargo-tarpaulin
          cargo tarpaulin --out Xml --all-features --workspace

      - name: Upload coverage
        uses: codecov/codecov-action@v3
        with:
          file: ./cobertura.xml
          fail_ci_if_error: true

      - name: Check coverage threshold
        run: |
          cargo tarpaulin --out Json --all-features --workspace
          # Fail if coverage < 80%
          coverage=$(jq '.files | map(.coverage) | add / length' tarpaulin-report.json)
          if (( $(echo "$coverage < 80" | bc -l) )); then
            echo "Coverage $coverage% is below 80%"
            exit 1
          fi
```

---

## Checklist: Immediate Actions

### This Week
- [ ] Add 4 missing provider integration tests (Gemini, Droid, OpenCode, Cursor)
- [ ] Improve assertions in existing integration tests
- [ ] Fix/remove commented performance test
- [ ] Create tests/common/mod.rs utilities module

### Next Week
- [ ] Add 35 provider unit tests (5 per provider)
- [ ] Create 15 error handling tests
- [ ] Set up fixture categories (valid/, invalid/, edge-cases/)
- [ ] Add 10 invalid/edge-case fixtures

### Next Sprint
- [ ] Add 10-15 file watching integration tests
- [ ] Set up CI coverage reporting
- [ ] Add concurrent access tests
- [ ] Create E2E test infrastructure

---

## Useful Commands

```bash
# Run all tests
cargo test --all

# Run only unit tests
cargo test --lib

# Run only integration tests
cargo test --tests

# Run specific test
cargo test test_claude_extractor -- --nocapture

# Run tests in specific package
cargo test -p message-watcher

# Run with coverage (requires cargo-tarpaulin)
cargo tarpaulin --all-features --workspace

# Watch mode (requires cargo-watch)
cargo watch -x test

# Generate coverage HTML report
cargo tarpaulin --out Html --all-features
open tarpaulin-report.html
```

---

## Questions?

Refer to:
- Full audit: `TEST_AUDIT_REPORT.md`
- Testing skill: `~/.claude/skills/testing/`
- Rust testing book: https://doc.rust-lang.org/book/ch11-00-testing.html
