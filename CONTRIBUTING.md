# Contributing to message-extractor

Thank you for your interest in contributing! This document provides guidelines and instructions for contributing to the project.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [How to Contribute](#how-to-contribute)
- [Adding a New Provider](#adding-a-new-provider)
- [Code Style](#code-style)
- [Testing Guidelines](#testing-guidelines)
- [Commit Messages](#commit-messages)
- [Pull Request Process](#pull-request-process)

## Code of Conduct

- Be respectful and inclusive
- Provide constructive feedback
- Focus on what is best for the project and community
- Show empathy towards other contributors

## Getting Started

### Prerequisites

- Rust 1.70+ (latest stable recommended)
- Cargo
- mise (for task running)
- For frontend: Trunk and wasm32-unknown-unknown target

### Development Setup

1. **Clone the repository**:
   ```bash
   git clone https://github.com/yourusername/message-extractor.git
   cd message-extractor
   ```

2. **Install dependencies**:
   ```bash
   # Install Rust toolchain
   rustup update stable

   # Install frontend tools (if working on UI)
   cargo install --locked trunk
   rustup target add wasm32-unknown-unknown
   ```

3. **Build the project**:
   ```bash
   cargo build
   ```

4. **Run tests**:
   ```bash
   cargo test
   ```

5. **Run the full system**:
   ```bash
   # Terminal 1: Start backend
   mise run watcher:run

   # Terminal 2: Start frontend
   cd frontend && mise exec -- trunk serve
   ```

## How to Contribute

### Reporting Bugs

When reporting bugs, please include:
- A clear, descriptive title
- Steps to reproduce the issue
- Expected vs actual behavior
- Your environment (OS, Rust version, provider being used)
- Relevant logs or error messages

### Suggesting Features

Feature requests are welcome! Please:
- Check existing issues to avoid duplicates
- Clearly describe the feature and its use case
- Explain why this feature would be useful
- Consider implementation complexity

### Improving Documentation

Documentation improvements are always appreciated:
- Fix typos or unclear wording
- Add examples or use cases
- Improve code comments
- Update architecture diagrams
- Add troubleshooting guides

## Adding a New Provider

To add support for a new AI assistant:

### 1. Create the Provider Module

Create `src/providers/your_provider.rs`:

```rust
use async_trait::async_trait;
use crate::{
    error::Result,
    extractor::MessageExtractor,
    types::{MessageRole, Provider, SimpleMessage},
};
use std::path::Path;
use tokio::fs;

pub struct YourProviderExtractor;

#[async_trait]
impl MessageExtractor for YourProviderExtractor {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>> {
        // 1. Read the file
        let content = fs::read_to_string(session_path).await?;

        // 2. Parse provider-specific format
        let parsed: YourProviderFormat = serde_json::from_str(&content)?;

        // 3. Convert to SimpleMessage
        let messages = parsed.messages.into_iter()
            .map(|msg| SimpleMessage {
                role: match msg.role.as_str() {
                    "user" => MessageRole::User,
                    "assistant" => MessageRole::Assistant,
                    _ => MessageRole::System,
                },
                content: msg.content,
                timestamp: msg.timestamp.map(|ts| parse_timestamp(ts)),
            })
            .collect();

        Ok(messages)
    }

    fn provider(&self) -> Provider {
        Provider::YourProvider
    }
}

// Helper types for parsing
#[derive(serde::Deserialize)]
struct YourProviderFormat {
    messages: Vec<YourProviderMessage>,
}

#[derive(serde::Deserialize)]
struct YourProviderMessage {
    role: String,
    content: String,
    timestamp: Option<String>,
}
```

### 2. Update the Provider Enum

In `src/types.rs`, add your provider to the `Provider` enum:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Provider {
    Claude,
    Cursor,
    // ... existing providers ...
    YourProvider,  // Add this
}
```

### 3. Register the Provider

In `src/providers/mod.rs`:

```rust
mod your_provider;
pub use your_provider::YourProviderExtractor;
```

In `src/registry.rs`, add to the builder:

```rust
impl ExtractorRegistry {
    pub fn new() -> Self {
        Self::builder()
            // ... existing providers ...
            .register(Provider::YourProvider, YourProviderExtractor)
            .build()
    }
}
```

### 4. Add Configuration

In `message-watcher/src/config.rs`, add the default path:

```rust
impl Default for WatcherConfig {
    fn default() -> Self {
        // ...
        paths.insert(Provider::YourProvider, home_dir.join(".yourprovider/sessions"));
        // ...
    }
}
```

### 5. Create Test Fixtures

Create `tests/fixtures/your_provider_session.json` with a sample session file.

### 6. Add Tests

In `tests/integration_tests.rs`:

```rust
#[tokio::test]
async fn test_your_provider_extractor() {
    let extractor = YourProviderExtractor;
    let path = Path::new("tests/fixtures/your_provider_session.json");

    let messages = extractor.extract_messages(path).await.unwrap();

    assert_eq!(messages.len(), 3); // Adjust based on fixture
    assert_eq!(messages[0].role, MessageRole::User);
    assert!(!messages[0].content.is_empty());
}
```

### 7. Update Documentation

- Add provider details to main `README.md`
- Update `ARCHITECTURE.md` if needed
- Document any provider-specific quirks

## Code Style

### Rust Style Guidelines

We follow the official Rust style guide with these specifics:

1. **Formatting**: Use `rustfmt`
   ```bash
   cargo fmt
   ```

2. **Linting**: Address all `clippy` warnings
   ```bash
   cargo clippy --all-targets
   ```

3. **Error Handling**:
   - Use `Result` for fallible operations
   - Use `thiserror` for error types
   - Avoid `unwrap()`/`expect()` in library code
   - Use `unwrap()`/`expect()` sparingly in binaries with clear justification

4. **Async**: Use `tokio` and `async-trait` consistently

5. **Documentation**:
   - Add doc comments for public APIs
   - Include examples in doc comments where helpful
   - Use `///` for item documentation
   - Use `//!` for module documentation

### Example Documentation

```rust
/// Extracts messages from an AI assistant session file
///
/// # Arguments
///
/// * `session_path` - Path to the session file
///
/// # Returns
///
/// A vector of extracted messages in chronological order
///
/// # Errors
///
/// Returns an error if:
/// - The file cannot be read
/// - The file format is invalid
/// - The content cannot be parsed
///
/// # Examples
///
/// ```no_run
/// use message_extractor::{ClaudeExtractor, MessageExtractor};
/// use std::path::Path;
///
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let extractor = ClaudeExtractor;
/// let messages = extractor.extract_messages(
///     Path::new("~/.claude/projects/session.jsonl")
/// ).await?;
/// println!("Extracted {} messages", messages.len());
/// # Ok(())
/// # }
/// ```
pub async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>>;
```

## Testing Guidelines

### Test Coverage

Aim for high test coverage:
- All provider extractors must have tests
- Core functionality must be tested
- Edge cases should be covered
- Error paths should be tested

### Test Organization

```text
tests/
├── fixtures/          # Test data
│   ├── claude_session.jsonl
│   └── cursor_session.json
└── integration_tests.rs  # Integration tests

src/
└── providers/
    └── claude.rs     # Unit tests at bottom of file
```

### Writing Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_extract_messages() {
        // Arrange
        let extractor = ClaudeExtractor;
        let path = Path::new("tests/fixtures/claude_session.jsonl");

        // Act
        let messages = extractor.extract_messages(path).await.unwrap();

        // Assert
        assert_eq!(messages.len(), 5);
        assert_eq!(messages[0].role, MessageRole::User);
    }

    #[tokio::test]
    async fn test_handles_empty_file() {
        let extractor = ClaudeExtractor;
        let path = Path::new("tests/fixtures/empty.jsonl");

        let messages = extractor.extract_messages(path).await.unwrap();

        assert!(messages.is_empty());
    }
}
```

### Running Tests

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_claude_extractor

# Run tests in specific package
cargo test -p message-watcher

# Run with coverage (requires cargo-tarpaulin)
cargo tarpaulin --out Html
```

## Commit Messages

We follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

### Format

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

### Types

- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `perf`: Performance improvements
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

### Examples

```
feat(providers): add support for Gemini assistant

Implements MessageExtractor for Gemini session files.
Adds test fixtures and integration tests.

Closes #42
```

```
fix(watcher): prevent watcher from being dropped

The RecommendedWatcher was being dropped when run() returned,
causing event processing to stop. Now stored in WatcherState
to maintain its lifetime.
```

```
docs: add architecture overview and contribution guide

- Create ARCHITECTURE.md with system diagrams
- Create CONTRIBUTING.md with guidelines
- Update README.md with getting started guide
```

## Pull Request Process

### Before Submitting

1. **Update your branch**:
   ```bash
   git fetch origin
   git rebase origin/main
   ```

2. **Run quality checks**:
   ```bash
   cargo fmt
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

3. **Update documentation** if needed:
   - Update README if adding features
   - Update ARCHITECTURE if changing structure
   - Add doc comments for new public APIs

4. **Add tests** for new functionality

### PR Template

When creating a PR, include:

**Description**
- What does this PR do?
- Why is this change needed?

**Testing**
- What testing did you do?
- Are there new tests?

**Checklist**
- [ ] Code formatted with `cargo fmt`
- [ ] No clippy warnings
- [ ] Tests pass
- [ ] Documentation updated
- [ ] Commit messages follow convention

### Review Process

1. A maintainer will review your PR
2. Address any feedback
3. Once approved, a maintainer will merge

### After Merge

Your contribution will be included in the next release. Thank you!

## Questions?

If you have questions:
- Open an issue for discussion
- Check existing documentation
- Look at similar PRs for examples

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
