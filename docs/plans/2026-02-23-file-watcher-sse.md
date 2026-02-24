# File Watcher SSE Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a file watching system that monitors AI assistant session files and streams new messages to a Yew frontend via Server-Sent Events.

**Architecture:** Single async watcher using `notify` monitors all provider directories. File events trigger async message extraction tasks that identify new messages by diffing against tracked state. New messages broadcast to SSE clients via `tokio::sync::broadcast`. Axum serves SSE endpoint.

**Tech Stack:** Rust, notify, axum, tokio, tower-http, message-extractor (existing library)

---

## Task 1: Create message-watcher Crate

**Files:**
- Create: `message-watcher/Cargo.toml`
- Create: `message-watcher/src/main.rs`

**Step 1: Create new crate in workspace root**

Run:
```bash
cd /Users/joe/dev/message-extractor
mkdir -p message-watcher/src
```

**Step 2: Write Cargo.toml**

Create `message-watcher/Cargo.toml`:
```toml
[package]
name = "message-watcher"
version = "0.1.0"
edition = "2021"

[dependencies]
message-extractor = { path = "../" }
notify = "6.1"
axum = "0.7"
tokio = { version = "1.0", features = ["full", "sync"] }
tower-http = { version = "0.5", features = ["cors"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
futures = "0.3"
tokio-stream = { version = "0.1", features = ["sync"] }
```

**Step 3: Write minimal main.rs**

Create `message-watcher/src/main.rs`:
```rust
fn main() {
    println!("Message watcher starting...");
}
```

**Step 4: Verify crate builds**

Run: `cd message-watcher && cargo build`
Expected: Build succeeds

**Step 5: Commit**

```bash
git add message-watcher/
git commit -m "feat: create message-watcher crate scaffold

Initial crate setup with dependencies for file watching and SSE server.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 2: Implement File State Tracking

**Files:**
- Create: `message-watcher/src/state.rs`
- Create: `message-watcher/src/lib.rs`
- Create: `message-watcher/tests/state_tests.rs`

**Step 1: Write failing test for FileState**

Create `message-watcher/tests/state_tests.rs`:
```rust
use std::time::SystemTime;

#[test]
fn test_file_state_creation() {
    use message_watcher::FileState;

    let state = FileState::new(5);
    assert_eq!(state.message_count(), 5);
    assert!(state.last_modified() <= SystemTime::now());
}

#[test]
fn test_file_state_update() {
    use message_watcher::FileState;

    let mut state = FileState::new(5);
    state.update(10);
    assert_eq!(state.message_count(), 10);
}
```

**Step 2: Run test to verify it fails**

Run: `cd message-watcher && cargo test`
Expected: FAIL with "module not found: message_watcher"

**Step 3: Create lib.rs**

Create `message-watcher/src/lib.rs`:
```rust
mod state;

pub use state::FileState;
```

**Step 4: Implement FileState**

Create `message-watcher/src/state.rs`:
```rust
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct FileState {
    message_count: usize,
    last_modified: SystemTime,
}

impl FileState {
    pub fn new(message_count: usize) -> Self {
        Self {
            message_count,
            last_modified: SystemTime::now(),
        }
    }

    pub fn message_count(&self) -> usize {
        self.message_count
    }

    pub fn last_modified(&self) -> SystemTime {
        self.last_modified
    }

    pub fn update(&mut self, new_count: usize) {
        self.message_count = new_count;
        self.last_modified = SystemTime::now();
    }
}
```

**Step 5: Run test to verify it passes**

Run: `cd message-watcher && cargo test`
Expected: PASS

**Step 6: Commit**

```bash
git add message-watcher/src/lib.rs message-watcher/src/state.rs message-watcher/tests/state_tests.rs
git commit -m "feat: implement FileState for tracking file changes

Tracks message count and last modified time per file.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 3: Implement MessageEvent Type

**Files:**
- Create: `message-watcher/src/event.rs`
- Modify: `message-watcher/src/lib.rs`
- Create: `message-watcher/tests/event_tests.rs`

**Step 1: Write failing test for MessageEvent serialization**

Create `message-watcher/tests/event_tests.rs`:
```rust
use message_extractor::{MessageRole, Provider, SimpleMessage};
use chrono::Utc;

#[test]
fn test_message_event_serialization() {
    use message_watcher::MessageEvent;

    let msg = SimpleMessage {
        role: MessageRole::User,
        content: "Hello".to_string(),
        timestamp: Some(Utc::now()),
    };

    let event = MessageEvent::new(
        Provider::Claude,
        "/path/to/file.jsonl".to_string(),
        msg,
    );

    let json = serde_json::to_string(&event).unwrap();
    assert!(json.contains("Claude"));
    assert!(json.contains("Hello"));
}
```

**Step 2: Run test to verify it fails**

Run: `cd message-watcher && cargo test test_message_event_serialization`
Expected: FAIL with "type not found: MessageEvent"

**Step 3: Implement MessageEvent**

Create `message-watcher/src/event.rs`:
```rust
use message_extractor::{Provider, SimpleMessage};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageEvent {
    provider: Provider,
    file_path: String,
    message: SimpleMessage,
}

impl MessageEvent {
    pub fn new(provider: Provider, file_path: String, message: SimpleMessage) -> Self {
        Self {
            provider,
            file_path,
            message,
        }
    }

    pub fn provider(&self) -> Provider {
        self.provider
    }

    pub fn file_path(&self) -> &str {
        &self.file_path
    }

    pub fn message(&self) -> &SimpleMessage {
        &self.message
    }
}
```

**Step 4: Add Provider serialization support**

Modify `message-extractor/src/types.rs:20-29`:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Provider {
    Claude,
    Codex,
    Copilot,
    Gemini,
    OpenCode,
    Droid,
    Cursor,
}
```

**Step 5: Update lib.rs exports**

Modify `message-watcher/src/lib.rs`:
```rust
mod event;
mod state;

pub use event::MessageEvent;
pub use state::FileState;
```

**Step 6: Add chrono dependency**

Modify `message-watcher/Cargo.toml` dependencies section:
```toml
chrono = { version = "0.4", features = ["serde"] }
```

**Step 7: Run test to verify it passes**

Run: `cd message-watcher && cargo test test_message_event_serialization`
Expected: PASS

**Step 8: Commit**

```bash
git add message-watcher/src/event.rs message-watcher/src/lib.rs message-watcher/tests/event_tests.rs message-watcher/Cargo.toml message-extractor/src/types.rs
git commit -m "feat: implement MessageEvent with serialization

Add MessageEvent type for SSE payload. Add Serialize/Deserialize to Provider enum.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 4: Implement Configuration

**Files:**
- Create: `message-watcher/src/config.rs`
- Modify: `message-watcher/src/lib.rs`
- Create: `message-watcher/tests/config_tests.rs`

**Step 1: Write failing test for default config**

Create `message-watcher/tests/config_tests.rs`:
```rust
use message_extractor::Provider;

#[test]
fn test_default_config() {
    use message_watcher::WatcherConfig;

    let config = WatcherConfig::default();

    // Should have all 7 providers
    assert_eq!(config.provider_paths().len(), 7);
    assert!(config.provider_paths().contains_key(&Provider::Claude));
    assert!(config.provider_paths().contains_key(&Provider::Cursor));

    // Should have default server address
    assert_eq!(config.server_addr().to_string(), "127.0.0.1:3030");

    // Should have default broadcast capacity
    assert_eq!(config.broadcast_capacity(), 100);
}
```

**Step 2: Run test to verify it fails**

Run: `cd message-watcher && cargo test test_default_config`
Expected: FAIL with "type not found: WatcherConfig"

**Step 3: Implement WatcherConfig**

Create `message-watcher/src/config.rs`:
```rust
use message_extractor::Provider;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct WatcherConfig {
    provider_paths: HashMap<Provider, PathBuf>,
    server_addr: SocketAddr,
    broadcast_capacity: usize,
}

impl WatcherConfig {
    pub fn provider_paths(&self) -> &HashMap<Provider, PathBuf> {
        &self.provider_paths
    }

    pub fn server_addr(&self) -> SocketAddr {
        self.server_addr
    }

    pub fn broadcast_capacity(&self) -> usize {
        self.broadcast_capacity
    }
}

impl Default for WatcherConfig {
    fn default() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let home_dir = PathBuf::from(home);

        let mut paths = HashMap::new();
        paths.insert(Provider::Claude, home_dir.join(".claude/projects"));
        paths.insert(Provider::Cursor, home_dir.join(".cursor/sessions"));
        paths.insert(Provider::Copilot, home_dir.join(".copilot/history"));
        paths.insert(Provider::Codex, home_dir.join(".codex/sessions"));
        paths.insert(Provider::Gemini, home_dir.join(".gemini/conversations"));
        paths.insert(Provider::OpenCode, home_dir.join(".opencode/sessions"));
        paths.insert(Provider::Droid, home_dir.join(".droid/chats"));

        Self {
            provider_paths: paths,
            server_addr: "127.0.0.1:3030".parse().unwrap(),
            broadcast_capacity: 100,
        }
    }
}
```

**Step 4: Update lib.rs exports**

Modify `message-watcher/src/lib.rs`:
```rust
mod config;
mod event;
mod state;

pub use config::WatcherConfig;
pub use event::MessageEvent;
pub use state::FileState;
```

**Step 5: Run test to verify it passes**

Run: `cd message-watcher && cargo test test_default_config`
Expected: PASS

**Step 6: Commit**

```bash
git add message-watcher/src/config.rs message-watcher/src/lib.rs message-watcher/tests/config_tests.rs
git commit -m "feat: implement WatcherConfig with default paths

Configure provider directories, server address, and broadcast capacity.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 5: Implement Message Extraction Logic

**Files:**
- Create: `message-watcher/src/extractor.rs`
- Modify: `message-watcher/src/lib.rs`
- Create: `message-watcher/tests/extractor_tests.rs`

**Step 1: Write failing test for new message extraction**

Create `message-watcher/tests/extractor_tests.rs`:
```rust
use message_extractor::{MessageRole, SimpleMessage};
use chrono::Utc;

#[test]
fn test_extract_new_messages() {
    use message_watcher::extract_new_messages;

    let all_messages = vec![
        SimpleMessage {
            role: MessageRole::User,
            content: "Message 1".to_string(),
            timestamp: Some(Utc::now()),
        },
        SimpleMessage {
            role: MessageRole::Assistant,
            content: "Message 2".to_string(),
            timestamp: Some(Utc::now()),
        },
        SimpleMessage {
            role: MessageRole::User,
            content: "Message 3".to_string(),
            timestamp: Some(Utc::now()),
        },
    ];

    // Already seen 2 messages, should extract only the 3rd
    let new_messages = extract_new_messages(all_messages.clone(), 2);
    assert_eq!(new_messages.len(), 1);
    assert_eq!(new_messages[0].content, "Message 3");

    // No new messages
    let no_new = extract_new_messages(all_messages.clone(), 3);
    assert_eq!(no_new.len(), 0);

    // All messages are new
    let all_new = extract_new_messages(all_messages.clone(), 0);
    assert_eq!(all_new.len(), 3);
}
```

**Step 2: Run test to verify it fails**

Run: `cd message-watcher && cargo test test_extract_new_messages`
Expected: FAIL with "function not found: extract_new_messages"

**Step 3: Implement extract_new_messages**

Create `message-watcher/src/extractor.rs`:
```rust
use message_extractor::SimpleMessage;

/// Extract messages that are new (not yet seen based on previous count)
pub fn extract_new_messages(
    all_messages: Vec<SimpleMessage>,
    previous_count: usize,
) -> Vec<SimpleMessage> {
    all_messages.into_iter().skip(previous_count).collect()
}
```

**Step 4: Update lib.rs exports**

Modify `message-watcher/src/lib.rs`:
```rust
mod config;
mod event;
mod extractor;
mod state;

pub use config::WatcherConfig;
pub use event::MessageEvent;
pub use extractor::extract_new_messages;
pub use state::FileState;
```

**Step 5: Run test to verify it passes**

Run: `cd message-watcher && cargo test test_extract_new_messages`
Expected: PASS

**Step 6: Commit**

```bash
git add message-watcher/src/extractor.rs message-watcher/src/lib.rs message-watcher/tests/extractor_tests.rs
git commit -m "feat: implement extract_new_messages utility

Extract only messages not yet seen based on previous count.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 6: Implement File Watcher Core

**Files:**
- Create: `message-watcher/src/watcher.rs`
- Modify: `message-watcher/src/lib.rs`

**Step 1: Implement WatcherState**

Create `message-watcher/src/watcher.rs`:
```rust
use crate::{FileState, MessageEvent, WatcherConfig};
use message_extractor::{ExtractorRegistry, Provider};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tracing::{error, info, warn};

pub type StateMap = Arc<RwLock<HashMap<PathBuf, FileState>>>;

pub struct WatcherState {
    config: WatcherConfig,
    registry: ExtractorRegistry,
    file_states: StateMap,
    event_tx: broadcast::Sender<MessageEvent>,
}

impl WatcherState {
    pub fn new(config: WatcherConfig) -> (Self, broadcast::Receiver<MessageEvent>) {
        let (tx, rx) = broadcast::channel(config.broadcast_capacity());

        let state = Self {
            config,
            registry: ExtractorRegistry::new(),
            file_states: Arc::new(RwLock::new(HashMap::new())),
            event_tx: tx,
        };

        (state, rx)
    }

    pub fn event_sender(&self) -> broadcast::Sender<MessageEvent> {
        self.event_tx.clone()
    }

    pub fn file_states(&self) -> StateMap {
        self.file_states.clone()
    }

    pub fn config(&self) -> &WatcherConfig {
        &self.config
    }

    pub fn registry(&self) -> &ExtractorRegistry {
        &self.registry
    }
}
```

**Step 2: Update lib.rs exports**

Modify `message-watcher/src/lib.rs`:
```rust
mod config;
mod event;
mod extractor;
mod state;
mod watcher;

pub use config::WatcherConfig;
pub use event::MessageEvent;
pub use extractor::extract_new_messages;
pub use state::FileState;
pub use watcher::WatcherState;
```

**Step 3: Verify it compiles**

Run: `cd message-watcher && cargo build`
Expected: Build succeeds

**Step 4: Commit**

```bash
git add message-watcher/src/watcher.rs message-watcher/src/lib.rs
git commit -m "feat: implement WatcherState structure

Central state management for file watcher with broadcast channel.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 7: Implement File Event Handler

**Files:**
- Modify: `message-watcher/src/watcher.rs`

**Step 1: Add handle_file_event function**

Add to `message-watcher/src/watcher.rs`:
```rust
use crate::extract_new_messages;
use std::path::Path;

impl WatcherState {
    /// Handle a file system event for a specific file
    pub async fn handle_file_event(&self, path: &Path, provider: Provider) {
        info!("Handling file event: {:?}", path);

        // Get the extractor for this provider
        let extractor = match self.registry.get(provider) {
            Some(ext) => ext,
            None => {
                error!("No extractor found for provider: {:?}", provider);
                return;
            }
        };

        // Extract all messages from file
        let all_messages = match extractor.extract_messages(path).await {
            Ok(msgs) => msgs,
            Err(e) => {
                error!("Failed to extract messages from {:?}: {}", path, e);
                return;
            }
        };

        let current_count = all_messages.len();

        // Check previous state
        let states = self.file_states.read().await;
        let previous_count = states.get(path).map(|s| s.message_count()).unwrap_or(0);
        drop(states);

        // Extract new messages
        let new_messages = extract_new_messages(all_messages, previous_count);

        if new_messages.is_empty() {
            info!("No new messages in {:?}", path);
        } else {
            info!("Found {} new messages in {:?}", new_messages.len(), path);

            // Broadcast each new message
            for message in new_messages {
                let event = MessageEvent::new(
                    provider,
                    path.display().to_string(),
                    message,
                );

                if let Err(e) = self.event_tx.send(event) {
                    warn!("Failed to send event (no receivers?): {}", e);
                }
            }
        }

        // Update state
        let mut states = self.file_states.write().await;
        states
            .entry(path.to_path_buf())
            .and_modify(|s| s.update(current_count))
            .or_insert_with(|| FileState::new(current_count));
    }
}
```

**Step 2: Verify it compiles**

Run: `cd message-watcher && cargo build`
Expected: Build succeeds

**Step 3: Commit**

```bash
git add message-watcher/src/watcher.rs
git commit -m "feat: implement handle_file_event logic

Extract new messages and broadcast to SSE clients.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 8: Implement Provider Path Resolution

**Files:**
- Modify: `message-watcher/src/watcher.rs`

**Step 1: Add provider_for_path function**

Add to `message-watcher/src/watcher.rs`:
```rust
impl WatcherState {
    /// Determine which provider a file path belongs to
    pub fn provider_for_path(&self, path: &Path) -> Option<Provider> {
        for (provider, dir) in self.config.provider_paths() {
            if path.starts_with(dir) {
                return Some(*provider);
            }
        }
        None
    }
}
```

**Step 2: Verify it compiles**

Run: `cd message-watcher && cargo build`
Expected: Build succeeds

**Step 3: Commit**

```bash
git add message-watcher/src/watcher.rs
git commit -m "feat: add provider_for_path resolver

Determine provider from file path prefix matching.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 9: Implement File Initialization

**Files:**
- Modify: `message-watcher/src/watcher.rs`

**Step 1: Add initialize_file_states function**

Add to `message-watcher/src/watcher.rs`:
```rust
use std::fs;

impl WatcherState {
    /// Initialize file states by scanning all provider directories
    /// This populates the state map without sending events (fresh start)
    pub async fn initialize_file_states(&self) {
        info!("Initializing file states...");

        for (provider, dir) in self.config.provider_paths() {
            if !dir.exists() {
                warn!("Provider directory does not exist: {:?}", dir);
                continue;
            }

            let entries = match fs::read_dir(dir) {
                Ok(e) => e,
                Err(e) => {
                    error!("Failed to read directory {:?}: {}", dir, e);
                    continue;
                }
            };

            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();

                if !path.is_file() {
                    continue;
                }

                // Get extractor
                let extractor = match self.registry.get(*provider) {
                    Some(ext) => ext,
                    None => continue,
                };

                // Extract messages to get count
                match extractor.extract_messages(&path).await {
                    Ok(messages) => {
                        let mut states = self.file_states.write().await;
                        states.insert(path.clone(), FileState::new(messages.len()));
                        info!("Initialized {:?} with {} messages", path, messages.len());
                    }
                    Err(e) => {
                        warn!("Failed to initialize {:?}: {}", path, e);
                    }
                }
            }
        }

        info!("File state initialization complete");
    }
}
```

**Step 2: Verify it compiles**

Run: `cd message-watcher && cargo build`
Expected: Build succeeds

**Step 3: Commit**

```bash
git add message-watcher/src/watcher.rs
git commit -m "feat: implement initialize_file_states

Scan directories on startup to populate state without sending events.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 10: Implement Notify Watcher

**Files:**
- Modify: `message-watcher/src/watcher.rs`

**Step 1: Add run_watcher function**

Add to `message-watcher/src/watcher.rs`:
```rust
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::sync::Arc;

impl WatcherState {
    /// Run the file system watcher
    pub async fn run_watcher(self: Arc<Self>) -> notify::Result<()> {
        info!("Starting file system watcher...");

        // Initialize states first
        self.initialize_file_states().await;

        let (tx, mut rx) = tokio::sync::mpsc::channel(100);

        // Create notify watcher
        let mut watcher = RecommendedWatcher::new(
            move |res: notify::Result<Event>| {
                if let Ok(event) = res {
                    let _ = tx.blocking_send(event);
                }
            },
            Config::default(),
        )?;

        // Watch all provider directories
        for dir in self.config.provider_paths().values() {
            if dir.exists() {
                watcher.watch(dir, RecursiveMode::Recursive)?;
                info!("Watching directory: {:?}", dir);
            } else {
                warn!("Skipping non-existent directory: {:?}", dir);
            }
        }

        // Process events
        while let Some(event) = rx.recv().await {
            self.handle_event(event).await;
        }

        Ok(())
    }

    async fn handle_event(&self, event: Event) {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) => {
                for path in event.paths {
                    if !path.is_file() {
                        continue;
                    }

                    let provider = match self.provider_for_path(&path) {
                        Some(p) => p,
                        None => {
                            warn!("Unknown provider for path: {:?}", path);
                            continue;
                        }
                    };

                    let state = self.clone();
                    tokio::spawn(async move {
                        state.handle_file_event(&path, provider).await;
                    });
                }
            }
            _ => {}
        }
    }

    fn clone(&self) -> Arc<Self> {
        Arc::new(Self {
            config: self.config.clone(),
            registry: ExtractorRegistry::new(),
            file_states: self.file_states.clone(),
            event_tx: self.event_tx.clone(),
        })
    }
}
```

**Step 2: Verify it compiles**

Run: `cd message-watcher && cargo build`
Expected: Build succeeds

**Step 3: Commit**

```bash
git add message-watcher/src/watcher.rs
git commit -m "feat: implement run_watcher with notify integration

Watch directories and spawn async tasks for file events.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 11: Implement SSE Server

**Files:**
- Create: `message-watcher/src/server.rs`
- Modify: `message-watcher/src/lib.rs`

**Step 1: Implement SSE handler**

Create `message-watcher/src/server.rs`:
```rust
use crate::MessageEvent;
use axum::{
    extract::State,
    response::sse::{Event, Sse},
    routing::get,
    Router,
};
use futures::stream::Stream;
use std::convert::Infallible;
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;
use tower_http::cors::{Any, CorsLayer};

pub fn create_router(tx: broadcast::Sender<MessageEvent>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/events", get(events_handler))
        .route("/health", get(health_handler))
        .with_state(tx)
        .layer(cors)
}

async fn events_handler(
    State(tx): State<broadcast::Sender<MessageEvent>>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|result| match result {
        Ok(event) => {
            let json = serde_json::to_string(&event).ok()?;
            Some(Ok(Event::default().data(json)))
        }
        Err(_) => None, // Lagged, skip
    });

    Sse::new(stream)
}

async fn health_handler() -> &'static str {
    "OK"
}
```

**Step 2: Update lib.rs exports**

Modify `message-watcher/src/lib.rs`:
```rust
mod config;
mod event;
mod extractor;
mod server;
mod state;
mod watcher;

pub use config::WatcherConfig;
pub use event::MessageEvent;
pub use extractor::extract_new_messages;
pub use server::create_router;
pub use state::FileState;
pub use watcher::WatcherState;
```

**Step 3: Verify it compiles**

Run: `cd message-watcher && cargo build`
Expected: Build succeeds

**Step 4: Commit**

```bash
git add message-watcher/src/server.rs message-watcher/src/lib.rs
git commit -m "feat: implement SSE server with axum

Serve /events endpoint for SSE stream and /health for monitoring.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 12: Implement Main Entry Point

**Files:**
- Modify: `message-watcher/src/main.rs`

**Step 1: Implement main function**

Replace `message-watcher/src/main.rs`:
```rust
use message_watcher::{create_router, WatcherConfig, WatcherState};
use std::sync::Arc;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    info!("Starting message watcher...");

    // Create config
    let config = WatcherConfig::default();
    let addr = config.server_addr();

    // Create watcher state
    let (state, _rx) = WatcherState::new(config);
    let state = Arc::new(state);

    // Get broadcast sender for SSE
    let event_tx = state.event_sender();

    // Create router
    let app = create_router(event_tx);

    // Start watcher in background
    let watcher_state = state.clone();
    tokio::spawn(async move {
        if let Err(e) = watcher_state.run_watcher().await {
            eprintln!("Watcher error: {}", e);
        }
    });

    // Start server
    info!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
```

**Step 2: Verify it compiles**

Run: `cd message-watcher && cargo build`
Expected: Build succeeds

**Step 3: Commit**

```bash
git add message-watcher/src/main.rs
git commit -m "feat: implement main entry point

Start watcher and SSE server concurrently.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 13: Manual Integration Test

**Files:**
- None (manual testing)

**Step 1: Create test session file**

Run:
```bash
mkdir -p ~/.claude/projects
echo '{"role":"user","content":"test message","timestamp":"2026-02-23T12:00:00Z"}' > ~/.claude/projects/test-session.jsonl
```

**Step 2: Start the watcher**

Run: `cd message-watcher && RUST_LOG=info cargo run`
Expected: See "Listening on 127.0.0.1:3030" and initialization logs

**Step 3: Test SSE endpoint with curl**

In another terminal:
```bash
curl -N http://localhost:3030/events
```

Expected: Connection stays open (SSE stream)

**Step 4: Append to test file**

In another terminal:
```bash
echo '{"role":"assistant","content":"hello back","timestamp":"2026-02-23T12:01:00Z"}' >> ~/.claude/projects/test-session.jsonl
```

Expected: See event in curl output with the new message

**Step 5: Test health endpoint**

Run: `curl http://localhost:3030/health`
Expected: "OK"

**Step 6: Stop the server**

Press Ctrl+C in the server terminal
Expected: Clean shutdown

**Step 7: Clean up test file**

Run: `rm ~/.claude/projects/test-session.jsonl`

---

## Task 14: Add README Documentation

**Files:**
- Create: `message-watcher/README.md`

**Step 1: Write README**

Create `message-watcher/README.md`:
```markdown
# Message Watcher

A file watching service that monitors AI coding assistant session files and streams new messages via Server-Sent Events (SSE).

## Features

- Watches multiple provider directories (Claude, Cursor, Copilot, etc.)
- Extracts new messages using `message-extractor` library
- Streams messages to clients via SSE
- Fresh start behavior (only new messages after startup)
- Automatic reconnection support
- CORS-enabled for browser access

## Usage

### Start the server

```bash
cargo run
```

Server listens on `http://127.0.0.1:3030`

### Endpoints

- `GET /events` - SSE stream of new messages
- `GET /health` - Health check endpoint

### Environment Variables

- `RUST_LOG` - Logging level (default: `info`)

### Example Event Format

```json
{
  "provider": "Claude",
  "file_path": "/Users/joe/.claude/projects/session-123.jsonl",
  "message": {
    "role": "user",
    "content": "Hello!",
    "timestamp": "2026-02-23T18:47:00Z"
  }
}
```

## Architecture

- **File Watcher**: Uses `notify` to watch provider directories
- **State Tracking**: Maintains message counts per file to identify new messages
- **Extraction**: Uses `message-extractor` library for parsing provider formats
- **Broadcasting**: `tokio::sync::broadcast` channel for SSE fan-out
- **Server**: Axum-based HTTP server with SSE endpoint

## Provider Directories

Default paths (configurable):
- Claude: `~/.claude/projects`
- Cursor: `~/.cursor/sessions`
- Copilot: `~/.copilot/history`
- Codex: `~/.codex/sessions`
- Gemini: `~/.gemini/conversations`
- OpenCode: `~/.opencode/sessions`
- Droid: `~/.droid/chats`

## Yew Frontend Integration

```rust
use web_sys::EventSource;
use yew::prelude::*;

#[function_component(MessageStream)]
pub fn message_stream() -> Html {
    let messages = use_state(Vec::new);

    use_effect_with((), {
        let messages = messages.clone();
        move |_| {
            let event_source = EventSource::new("http://localhost:3030/events").unwrap();

            let onmessage = Closure::wrap(Box::new(move |event: MessageEvent| {
                let data = event.data().as_string().unwrap();
                // Parse and update state
            }) as Box<dyn FnMut(_)>);

            event_source.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
            onmessage.forget();

            || drop(event_source)
        }
    });

    html! {
        // Render messages
    }
}
```

## Development

### Build

```bash
cargo build
```

### Run with logging

```bash
RUST_LOG=debug cargo run
```

### Test

```bash
cargo test
```
```

**Step 2: Commit**

```bash
git add message-watcher/README.md
git commit -m "docs: add message-watcher README

Document usage, architecture, and Yew integration.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 15: Update Root README

**Files:**
- Modify: `README.md`

**Step 1: Add message-watcher section**

Add after line 17 in `README.md`:
```markdown

## Related Projects

### message-watcher

A companion service that watches AI assistant session files and streams new messages via Server-Sent Events.

See [message-watcher/README.md](message-watcher/README.md) for details.
```

**Step 2: Commit**

```bash
git add README.md
git commit -m "docs: add message-watcher to root README

Link to message-watcher documentation.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Success Criteria

- ✅ message-watcher crate builds successfully
- ✅ File watcher detects new files and modifications
- ✅ Only new messages extracted and sent (not historical)
- ✅ SSE endpoint streams events to connected clients
- ✅ Multiple clients can connect simultaneously
- ✅ Errors logged without stopping watcher
- ✅ Fresh start behavior verified
- ✅ Works with Claude provider (others will work similarly)
- ✅ Health endpoint responds
- ✅ Documentation complete

## Next Steps

After implementation:
1. Test with real Claude session files
2. Implement Yew frontend component
3. Add integration tests for other providers
4. Consider adding message filtering options
5. Add metrics/monitoring
6. Consider persisting messages to database
