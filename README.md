# Message Extractor

A Rust library for extracting user messages and AI responses from various AI coding assistant session files.

## Features

- **Trait-based design** for extensible provider support
- **Async I/O** for efficient file processing
- **Type-safe** error handling with `thiserror`
- **7 provider implementations**:
  - Claude
  - Codex
  - Copilot
  - Gemini
  - OpenCode
  - Droid
  - Cursor

## Related Projects

### message-watcher

A companion service that watches AI assistant session files and streams new messages via Server-Sent Events.

See [message-watcher/README.md](message-watcher/README.md) for details.

### frontend

Yew-based web UI for viewing message streams in real-time.

See [frontend/README.md](frontend/README.md) for details.

**Quick start:**
```bash
cd frontend
mise exec -- trunk serve
```

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
message-extractor = "0.1.0"
```

## Usage

```rust
use message_extractor::{ExtractorRegistry, Provider};
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create registry with all providers
    let registry = ExtractorRegistry::new();

    // Get extractor for a specific provider
    let extractor = registry
        .get(Provider::Claude)
        .expect("Claude extractor should be registered");

    // Extract messages from a session file
    let messages = extractor
        .extract_messages(Path::new("~/.claude/projects/session-123.jsonl"))
        .await?;

    // Process messages
    for msg in messages {
        println!("{:?}: {}", msg.role, msg.content);
        if let Some(ts) = msg.timestamp {
            println!("  at {}", ts);
        }
    }

    Ok(())
}
```

## Architecture

### Core Types

- **`SimpleMessage`**: Contains role, content, and optional timestamp
- **`MessageRole`**: Enum for User, Assistant, and System roles
- **`Provider`**: Enum for all supported providers

### Trait Design

The `MessageExtractor` trait defines the interface all providers implement:

```rust
#[async_trait]
pub trait MessageExtractor: Send + Sync {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>>;
    fn provider(&self) -> Provider;
}
```

### Registry Pattern

The `ExtractorRegistry` provides a centralized way to access all provider extractors:

```rust
let registry = ExtractorRegistry::new();
let extractor = registry.get(Provider::Claude)?;
```

## Provider Details

### Claude
- **Format**: JSONL (line-delimited JSON)
- **Location**: `~/.claude/projects/*.jsonl`
- **Content**: Supports both string and array content blocks

### Codex
- **Format**: JSONL
- **Fields**: `role`, `content`, `timestamp`

### Copilot
- **Format**: JSON
- **Structure**: `{ "history": [...] }`
- **Timestamp**: Unix timestamp (seconds)

### Gemini
- **Format**: JSON
- **Structure**: `{ "contents": [...] }`
- **Content**: Parts array with text blocks

### OpenCode
- **Format**: JSONL
- **Fields**: `role`, `content`, `created_at`

### Droid
- **Format**: JSON
- **Structure**: `{ "messages": [...] }`

### Cursor
- **Format**: JSON
- **Structure**: `{ "conversation": [...] }`
- **Timestamp**: Unix timestamp (milliseconds)

## Helper Functions

### Filter Conversation

Remove system messages from a message list:

```rust
use message_extractor::filter_conversation;

let filtered = filter_conversation(messages);
// Only user and assistant messages remain
```

## Running the Example

```bash
cargo run --example extract tests/fixtures/claude_session.jsonl
```

## Running Tests

```bash
# Run all tests
cargo test

# Run with verbose output
cargo test -- --nocapture

# Run specific test
cargo test test_claude_extractor
```

## Development

### Building

```bash
cargo build
```

### Linting

```bash
cargo clippy
```

### Formatting

```bash
cargo fmt
```

## Extending

To add a new provider:

1. Create `src/providers/new_provider.rs`
2. Implement the `MessageExtractor` trait
3. Add to `src/providers/mod.rs`
4. Register in `ExtractorRegistry::new()`
5. Add test fixture in `tests/fixtures/`
6. Add integration test

Example:

```rust
use async_trait::async_trait;
use crate::extractor::MessageExtractor;
use crate::types::{SimpleMessage, Provider};
use crate::error::Result;

pub struct NewProviderExtractor;

#[async_trait]
impl MessageExtractor for NewProviderExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        // Implementation here
    }

    fn provider(&self) -> Provider {
        Provider::NewProvider
    }
}
```

## License

MIT

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
